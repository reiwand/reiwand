use super::{ANSWER, SERVICE, SILENT, call, restart};
use crate::bus::block_on;
use reiwand_core::dbus::{BUS_NAME, OBJECT_PATH};
use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::time::{Duration, Instant};

struct Fake(Arc<AtomicU32>, Duration);

#[zbus::interface(name = "io.github.reiwand.Daemon1")]
impl Fake {
    async fn restart(&self) {
        self.0.fetch_add(1, SeqCst);
        tokio::time::sleep(self.1).await;
    }
}

async fn service(address: &str, late: Duration) -> (zbus::Connection, Arc<AtomicU32>) {
    let asked = Arc::new(AtomicU32::new(0));
    let fake = Fake(asked.clone(), late);
    let built = zbus::connection::Builder::address(address).name(BUS_NAME);
    (built.serve_at(OBJECT_PATH, fake).build().await.unwrap(), asked)
}

async fn client(address: &str) -> zbus::Connection {
    zbus::connection::Builder::address(address).build().await.unwrap()
}

#[test]
fn the_service_table_knows_only_restart() {
    assert_eq!(SERVICE, &[("Service", "Restart", &[] as &[&str])]);
    assert!(block_on(call("Stop")).is_err());
}

#[test]
fn a_running_service_is_asked_to_restart_itself() {
    let (mut bus, _dir, address) = crate::tests::private_bus();
    block_on(async {
        let (_service, asked) = service(&address, Duration::ZERO).await;
        restart(&client(&address).await, ANSWER).await.expect("the running service was not restarted");
        assert_eq!(asked.load(SeqCst), 1);
    });
    bus.kill().ok();
}

#[test]
fn a_service_that_does_not_answer_is_reported_soon() {
    let (mut bus, _dir, address) = crate::tests::private_bus();
    block_on(async {
        let (_service, asked) = service(&address, Duration::from_secs(30)).await;
        let started = Instant::now();
        let refused = restart(&client(&address).await, Duration::from_millis(300)).await.unwrap_err();
        assert_eq!(refused.name, SILENT);
        assert!(started.elapsed() < Duration::from_secs(5) && asked.load(SeqCst) == 1);
    });
    bus.kill().ok();
}

#[test]
fn a_service_that_is_not_on_the_bus_is_started_by_the_bus() {
    let (mut bus, _dir, address) = crate::tests::private_bus();
    let refused = block_on(async { restart(&client(&address).await, ANSWER).await.unwrap_err() });
    assert!(refused.name.contains("ServiceUnknown"), "{}: {}", refused.name, refused.message);
    bus.kill().ok();
}
