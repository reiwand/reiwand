use super::{DECODED, IMAGES, image, kind};
use crate::compositor::lock;
use crate::ready::{Ready, key};
use image::RgbaImage;
use reiwand_scene::Scene;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex, mpsc};

type Pictures = Arc<Mutex<HashMap<String, RgbaImage>>>;
type Work = (Arc<Vec<u8>>, bool);
type Store<'a> = (&'a Ready, u32, &'a [AtomicU32; 2]);

pub(super) struct Warmed {
    files: HashMap<String, Arc<Vec<u8>>>,
    pictures: Pictures,
    ready: Arc<Ready>,
    limit_mb: u32,
    counts: Arc<[AtomicU32; 2]>,
}

fn fresh(
    (ready, limit_mb, counts): Store<'_>,
    bytes: &[u8],
    linear: bool,
) -> anyhow::Result<(String, RgbaImage)> {
    let name = key(bytes, linear);
    if let Some(image) = ready.read(&name) {
        counts[0].fetch_add(1, Ordering::Relaxed);
        return Ok((name, image));
    }
    let image = image(bytes, linear)?;
    counts[1].fetch_add(1, Ordering::Relaxed);
    if let Err(e) = ready.write(&name, &image, limit_mb) {
        tracing::debug!("a decoded picture was not kept: {e}");
    }
    Ok((name, image))
}

fn stills(scene: &Scene) -> Vec<(&str, bool)> {
    let still = scene.assets.values().filter(|a| !a.animated && IMAGES.contains(&kind(&a.path).as_str()));
    let mut seen = std::collections::HashSet::new();
    still.filter(|a| seen.insert((&a.path, a.linear))).map(|a| (a.path.as_str(), a.linear)).collect()
}

fn work(
    store: Store<'_>,
    queue: &Mutex<mpsc::Receiver<Work>>,
    pictures: &Pictures,
    wanted: &(dyn Fn() -> bool + Sync),
) {
    loop {
        let next = lock(queue).recv();
        let Ok((bytes, linear)) = next else { return };
        if wanted()
            && let Ok((name, image)) = fresh(store, &bytes, linear)
        {
            lock(pictures).insert(name, image);
        }
    }
}

impl Warmed {
    pub(super) fn of<E>(
        (ready, limit_mb): (&Arc<Ready>, u32),
        scene: &Scene,
        wanted: &(dyn Fn() -> bool + Sync),
        mut read: impl FnMut(&str) -> Result<Vec<u8>, E>,
    ) -> Result<Option<Warmed>, E> {
        let (stills, pictures, counts) = (stills(scene), Pictures::default(), Arc::default());
        let (mut files, mut room) = (HashMap::new(), DECODED);
        let (send, queue) = mpsc::channel::<Work>();
        let (queue, limits) = (Mutex::new(queue), reiwand_render::picture_limits());
        let workers = std::thread::available_parallelism().map_or(1, usize::from).min(stills.len());
        let read_all = std::thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| work((ready, limit_mb, &counts), &queue, &pictures, wanted));
            }
            let send = send;
            for (path, linear) in stills {
                if !wanted() {
                    return Ok(false);
                }
                let bytes = Arc::new(read(path)?);
                let known = reiwand_render::measured(&bytes);
                let raw = known.filter(|(size, raw)| reiwand_render::within(*size, &limits) && *raw <= room);
                if let Some((_, raw)) = raw {
                    room -= raw;
                    send.send((bytes.clone(), linear)).ok();
                }
                files.insert(path.to_owned(), bytes);
            }
            Ok(true)
        });
        let warmed = Warmed { files, pictures, ready: ready.clone(), limit_mb, counts };
        read_all.map(|whole| whole.then_some(warmed))
    }

    pub(super) fn file(&mut self, path: &str) -> Option<Vec<u8>> {
        self.files.remove(path).map(Arc::unwrap_or_clone)
    }

    pub(super) fn still(
        &self,
    ) -> impl Fn(Vec<u8>, bool) -> anyhow::Result<RgbaImage> + Clone + Send + Sync + use<> {
        let (ready, pictures, limit_mb) = (self.ready.clone(), self.pictures.clone(), self.limit_mb);
        let counts = self.counts.clone();
        move |bytes, linear| {
            let warm = lock(&pictures).remove(&key(&bytes, linear));
            warm.map_or_else(
                || fresh((&ready, limit_mb, &counts), &bytes, linear).map(|(_, image)| image),
                Ok,
            )
        }
    }

    pub(super) fn settle(self) -> [u32; 2] {
        lock(&self.pictures).clear();
        [0, 1].map(|i| self.counts[i].load(Ordering::Relaxed))
    }
}
