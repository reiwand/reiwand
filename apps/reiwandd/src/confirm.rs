use crate::compositor::lock;
use crate::error::{Error, Result, denied};
use crate::inputs::{Grants, Hub};
use futures_util::StreamExt;
use reiwand_core::dbus::error::UNCONFIRMED;
use reiwand_core::model::Input;
use std::collections::{BTreeMap, HashMap};
use std::path::PathBuf;
use std::sync::{Arc, LazyLock, Mutex};
use std::time::{Duration, Instant};
use zbus::{Variant, fdo};

/// How long a close waits for the answer of the same click.
const LATE: Duration = Duration::from_millis(300);
const WAIT: Duration = Duration::from_secs(120);
const QUIET: Duration = Duration::from_secs(600);
const APP: &str = "io.github.reiwand";

type Asked = (String, Input);

static ASKED: LazyLock<Mutex<BTreeMap<Asked, Option<Instant>>>> = LazyLock::new(Default::default);

#[zbus::proxy(
    interface = "org.freedesktop.Notifications",
    default_service = "org.freedesktop.Notifications",
    default_path = "/org/freedesktop/Notifications"
)]
trait Notifications {
    #[allow(clippy::too_many_arguments)]
    fn notify(
        &self,
        app_name: &str,
        replaces_id: u32,
        app_icon: &str,
        summary: &str,
        body: &str,
        actions: &[&str],
        hints: HashMap<&str, Variant<'_>>,
        expire_timeout: i32,
    ) -> zbus::Result<u32>;

    fn close_notification(&self, id: u32) -> zbus::Result<()>;

    #[zbus(signal)]
    fn action_invoked(&self, id: u32, action_key: String) -> zbus::Result<()>;

    #[zbus(signal)]
    fn notification_closed(&self, id: u32, reason: u32) -> zbus::Result<()>;
}

pub(crate) async fn ask(
    bus: &zbus::Connection,
    (summary, body): (String, String),
    mut gone: tokio::sync::watch::Receiver<bool>,
) -> zbus::Result<Option<bool>> {
    if *gone.borrow() {
        return Ok(None);
    }
    let notes = NotificationsProxy::new(bus).await?;
    let (mut actions, mut closed) =
        (notes.receive_action_invoked().await?, notes.receive_notification_closed().await?);
    let (allow, deny) = crate::words::answers();
    let buttons = ["allow", allow.as_str(), "deny", deny.as_str()];
    let hints = HashMap::from([("desktop-entry", Variant::from(APP))]);
    let id = notes.notify("Reiwand", 0, APP, &summary, &body, &buttons, hints, 0).await?;
    // Plasma sends ActionInvoked and NotificationClosed for the same click almost together: the
    // answer is read first, and a close still waits a moment for an answer that comes after it.
    let answer = async {
        loop {
            tokio::select! {
                biased;
                Some(signal) = actions.next() => match signal.args() {
                    Ok(args) if args.id == id => return Some(args.action_key == "allow"),
                    _ => {}
                },
                Some(signal) = closed.next() => if signal.args().is_ok_and(|args| args.id == id) {
                    let late = async {
                        while let Some(signal) = actions.next().await {
                            if let Ok(args) = signal.args() && args.id == id {
                                return Some(args.action_key == "allow");
                            }
                        }
                        None
                    };
                    return tokio::time::timeout(LATE, late).await.ok().flatten();
                },
                else => return None,
            }
        }
    };
    let answer = tokio::select! {
        answer = tokio::time::timeout(WAIT, answer) => answer.ok(),
        _ = gone.wait_for(|gone| *gone) => None,
    };
    if answer.is_none() {
        let _ = notes.close_notification(id).await;
    }
    Ok(answer.flatten())
}

fn open(asked: &Asked, now: Instant) -> Result<bool> {
    let mut all = lock(&ASKED);
    all.retain(|_, quiet| quiet.is_none_or(|until| until > now));
    match all.get(asked) {
        Some(None) => Ok(false),
        Some(Some(_)) => {
            Err(denied("the user did not allow this input a moment ago; ask again in a few minutes"))
        }
        None => Ok(all.insert(asked.clone(), None).is_none()),
    }
}

pub(crate) fn questions() -> (Grants, Grants) {
    let (mut asking, mut quiet, now) = (Grants::new(), Grants::new(), Instant::now());
    for ((scene, input), until) in lock(&ASKED).iter() {
        let list = match until {
            None => &mut asking,
            Some(until) if *until > now => &mut quiet,
            Some(_) => continue,
        };
        list.entry(scene.clone()).or_default().insert(*input);
    }
    (asking, quiet)
}

pub(crate) async fn grant(
    bus: &zbus::Connection,
    hub: Arc<Hub>,
    path: PathBuf,
    (scene, key, title): (String, String, String),
    input: Input,
) -> Result<()> {
    if !notifications(bus).await {
        return Err(nobody());
    }
    let now = Instant::now();
    if !open(&(scene.clone(), input), now)? {
        return Err(unconfirmed());
    }
    let mut group = vec![input];
    let more = lock(&hub.control).undecided(&scene, &key);
    for other in more.into_iter().filter(|i| *i != input && askable(*i)) {
        if open(&(scene.clone(), other), now).unwrap_or(false) {
            group.push(other);
        }
    }
    start(bus, hub, path, (scene, key, title), group);
    Err(unconfirmed())
}

fn start(
    bus: &zbus::Connection,
    hub: Arc<Hub>,
    path: PathBuf,
    package: (String, String, String),
    mut group: Vec<Input>,
) {
    group.sort();
    hub.changed();
    let gone = settle::listen(&package.0);
    if !lock(&hub.control).shown.values().any(|s| s.scene == package.0) {
        settle::withdraw(&package.0);
    }
    tokio::spawn(settle::ask_group(bus.clone(), hub, path, package, group, gone));
}

pub(crate) fn lights() -> Error {
    denied("only the app, the tray and reiwand-ctl give wallpapers the network or lights")
}

fn nobody() -> Error {
    denied("only the Reiwand app, the tray and reiwand-ctl grant inputs; nothing can ask the user")
}

pub(crate) fn askable(input: Input) -> bool {
    !matches!(input, Input::Network | Input::Rgb | Input::MediaNetwork | Input::AudioNetwork)
}

fn unconfirmed() -> Error {
    Error::Named(UNCONFIRMED, "the user is asked in a notification; the input is granted once allowed".into())
}

async fn notifications(bus: &zbus::Connection) -> bool {
    let name = "org.freedesktop.Notifications";
    let Ok(dbus) = fdo::DBusProxy::new(bus).await else { return false };
    let Ok(owned) = name.try_into() else { return false };
    let activatable =
        async { dbus.list_activatable_names().await.is_ok_and(|n| n.iter().any(|n| n.as_str() == name)) };
    dbus.name_has_owner(owned).await.unwrap_or(false) || activatable.await
}

#[cfg(test)]
mod decided;
mod settle;
pub(crate) use settle::{decide, withdraw};
#[cfg(test)]
pub(crate) mod tests;
#[cfg(test)]
mod withdrawn;
