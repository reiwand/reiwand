use super::motion::Motion;
use super::output::Output;
use super::pictures::Pictures;
use super::power::Power;
use super::slot::PlayerSlot;
use super::speakers::Speaker;
use super::{Command, OutputStatus, Reel, Settings};
use reiwand_pipewire::Exporter;
use reiwand_render::Renderer;
use reiwand_wayland::Window;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Instant;

mod arrive;
mod configure;
mod handle;
mod levels;
mod watch;

use watch::{Beat, Step};

pub(super) struct State {
    pub(super) renderer: &'static Renderer,
    pub(super) exporter: Arc<Exporter>,
    pub(super) settings: Settings,
    pub(super) outputs: BTreeMap<String, Output>,
    pub(super) players: HashMap<Reel, PlayerSlot>,
    pub(super) pages: HashMap<crate::pages::PageKey, super::pages::PageSlot>,
    pub(super) tx: mpsc::Sender<Command>,
    pub(super) status: Arc<Mutex<BTreeMap<String, OutputStatus>>>,
    pub(super) on_status: Box<dyn Fn(Vec<String>, bool) + Send>,
    pub(super) windows: HashMap<String, Window>,
    pub(super) motion: Motion,
    pub(super) power: Power,
    pub(super) speakers: BTreeMap<PathBuf, Speaker>,
    pub(super) locked: bool,
    pub(super) felt: Option<Instant>,
    pub(super) stills: usize,
    pub(super) levels: levels::Levels,
    pictures: Pictures,
    settling: Vec<mpsc::Sender<()>>,
    scripts: super::scripts::Scripts,
    beat: Beat,
    waiting: HashMap<String, arrive::Waiting>,
    pub(super) timed: HashMap<String, crate::timed::Pending>,
}

impl State {
    pub(super) fn new(
        renderer: &'static Renderer,
        exporter: Arc<Exporter>,
        settings: Settings,
        tx: mpsc::Sender<Command>,
        status: Arc<Mutex<BTreeMap<String, OutputStatus>>>,
    ) -> Self {
        let (outputs, players, windows) = (BTreeMap::new(), HashMap::new(), HashMap::new());
        let (on_status, motion) = (Box::new(|_, _| {}), Motion::new(renderer.software()));
        let power =
            Power { choice: settings.quality, ..Power::new(renderer.tier(), false, settings.max_fps) };
        let (speakers, locked) = (BTreeMap::new(), false);
        Self {
            renderer,
            exporter,
            settings,
            outputs,
            players,
            pages: HashMap::new(),
            tx,
            status,
            on_status,
            windows,
            motion,
            power,
            speakers,
            locked,
            felt: None,
            stills: 0,
            levels: levels::Levels::new(renderer),
            pictures: Pictures::default(),
            settling: Vec::new(),
            scripts: Default::default(),
            beat: Beat::new(),
            waiting: HashMap::new(),
            timed: HashMap::new(),
        }
    }

    pub(super) fn run(&mut self, rx: &mpsc::Receiver<Command>) {
        let all = watch::limit(self.renderer.gpu_timeout());
        let limits = watch::Limits { all, build: reiwand_render::build_timeout() };
        watch::watch(&self.beat, limits, reiwand_render::stuck_builds, watch::stuck)
            .unwrap_or_else(|e| tracing::warn!("cannot watch the render thread: {e}"));
        self.serve(rx);
        self.pages.clear();
        super::pages::settle();
    }

    fn serve(&mut self, rx: &mpsc::Receiver<Command>) {
        loop {
            self.beat.idle();
            let first = match self.next_deadline() {
                Some(deadline) => match rx.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                    Err(mpsc::RecvTimeoutError::Disconnected) => return,
                    received => received.ok(),
                },
                None => match rx.recv() {
                    Ok(command) => Some(command),
                    Err(_) => return,
                },
            };
            self.beat.busy();
            self.beat.at(Step::Commands);
            let batch: Vec<Command> =
                first.into_iter().chain(std::iter::from_fn(|| rx.try_recv().ok())).collect();
            let later = |i: usize, name: &String| {
                batch[i + 1..].iter().any(|c| matches!(c, Command::Configure(n, ..) if n == name))
            };
            let stale: Vec<bool> = batch
                .iter()
                .enumerate()
                .map(|(i, c)| matches!(c, Command::Configure(n, ..) if later(i, n)))
                .collect();
            for (command, stale) in batch.into_iter().zip(stale) {
                if !stale && !self.handle(command) {
                    return;
                }
            }
            self.want_lights();
            self.beat.at(Step::Players);
            self.sync_players();
            self.feed_inputs();
            self.beat.at(Step::Frames);
            self.take_video_frames();
            self.beat.at(Step::Pages);
            self.sync_pages();
            self.feed_pages();
            self.take_page_frames();
            self.start_fades();
            self.check_starvation();
            self.move_reliefs();
            self.feel(Instant::now());
            self.beat.at(Step::Drawing);
            self.render_due();
            self.beat.at(Step::Sounds);
            self.sync_sounds();
            self.publish_status();
            if self.waiting.is_empty() {
                self.settling.drain(..).for_each(|done| {
                    done.send(()).ok();
                });
            }
        }
    }
}
