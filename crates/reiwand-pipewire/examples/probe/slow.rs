use crate::AnyError;
use reiwand_pipewire::{Exporter, VideoFrame};
use std::sync::atomic::{AtomicU32, Ordering::SeqCst};
use std::sync::mpsc;
use std::time::{Duration, Instant};
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Id, Record};
use tracing::{Event, Metadata, Subscriber};

const SLOW: u32 = 4;

struct Slow(AtomicU32);

struct Allocating(bool);

impl Visit for Allocating {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        self.0 |= field.name() == "message" && format!("{value:?}") == "allocating a stream buffer";
    }
}

impl Subscriber for Slow {
    fn enabled(&self, _: &Metadata<'_>) -> bool {
        true
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut found = Allocating(false);
        event.record(&mut found);
        if found.0 && self.0.fetch_add(1, SeqCst) < SLOW {
            println!("allocating");
            std::thread::sleep(Duration::from_secs(1));
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

pub fn serve(seconds: u64) -> Result<(), AnyError> {
    tracing::subscriber::set_global_default(Slow(AtomicU32::new(0)))?;
    let (exporter, pixels) = (Exporter::start()?, vec![200u8; 64 * 32 * 4]);
    let (tx, rx) = mpsc::channel();
    exporter.ensure_stream("SLOW", 64, 32, Box::new(move |info| drop(tx.send(info))));
    println!("serial {}", rx.recv()??.serial);
    let ends = Instant::now() + Duration::from_secs(seconds);
    while Instant::now() < ends {
        exporter.write_frame("SLOW", VideoFrame { width: 64, height: 32, stride: 256, data: &pixels[..] })?;
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}
