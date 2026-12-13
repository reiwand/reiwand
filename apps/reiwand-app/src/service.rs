use crate::args::{fail, invalid};
use crate::bus::checking;
use reiwand_client::Error;
use reiwand_core::dbus::{BUS_NAME, INTERFACE, OBJECT_PATH};
use std::time::Duration;
use zbus::Connection;

pub const SERVICE: &[(&str, &str, &[&str])] = &[("Service", "Restart", &[])];

const UNIT: &str = "reiwandd.service";
const ANSWER: Duration = Duration::from_secs(5);
const SYSTEMD: (&str, &str, &str) =
    ("org.freedesktop.systemd1", "/org/freedesktop/systemd1", "org.freedesktop.systemd1.Manager");
const DBUS: (&str, &str, &str) = ("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus");
pub const SILENT: &str = "io.github.reiwand.Error.NoAnswer";

pub async fn call(member: &str) -> Result<String, Error> {
    if !SERVICE.iter().any(|(_, known, _)| *known == member) {
        return Err(invalid(format!("unknown method Service.{member}")));
    }
    if checking() {
        return Ok("[]".into());
    }
    let conn = reiwand_client::bus::session().await.map_err(fail)?;
    restart(&conn, ANSWER).await.map(|()| "[]".into())
}

async fn restart(conn: &Connection, answer: Duration) -> Result<(), Error> {
    if running(conn).await {
        let asked = conn.call_method(Some(BUS_NAME), OBJECT_PATH, Some(INTERFACE), "Restart", &());
        let silent = || Error { name: SILENT.into(), message: "the service did not answer".into() };
        return tokio::time::timeout(answer, asked).await.map_err(|_| silent())?.map(drop).map_err(fail);
    }
    let (to, path, iface) = SYSTEMD;
    conn.call_method(Some(to), path, Some(iface), "ResetFailedUnit", &(UNIT,)).await.ok();
    let (to, path, iface) = DBUS;
    conn.call_method(Some(to), path, Some(iface), "StartServiceByName", &(BUS_NAME, 0u32))
        .await
        .map(drop)
        .map_err(fail)
}

async fn running(conn: &Connection) -> bool {
    let (to, path, iface) = DBUS;
    let owned = conn.call_method(Some(to), path, Some(iface), "NameHasOwner", &(BUS_NAME,)).await;
    owned.ok().and_then(|reply| reply.body().deserialize::<bool>().ok()).unwrap_or(false)
}

#[cfg(test)]
mod tests;
