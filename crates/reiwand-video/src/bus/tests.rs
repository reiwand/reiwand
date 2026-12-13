use super::Pipe;
use crate::{Event, Shared};
use gstreamer as gst;
use std::sync::{Arc, Mutex, mpsc};
use std::time::Duration;

fn pipeline(source: &std::path::Path) -> gst::Element {
    let line = format!("filesrc location=\"{}\" ! fakesink", source.display());
    gst::parse::launch(&line).unwrap()
}

#[test]
fn starting_playback_returns_while_the_pipeline_is_still_changing_state() {
    crate::init().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let slow = dir.path().join("slow");
    assert!(std::process::Command::new("mkfifo").arg(&slow).status().unwrap().success());
    let (started, opened) = mpsc::channel();
    let source = pipeline(&slow);
    std::thread::spawn(move || {
        let pipe = Pipe::start(source, (String::new(), Shared::default()), Arc::new(|_| {}), false);
        started.send(pipe.map_err(|e| e.to_string())).unwrap();
    });
    let pipe = opened.recv_timeout(Duration::from_secs(2)).expect("starting waited for the pipeline");
    drop(std::fs::OpenOptions::new().write(true).open(&slow).unwrap());
    drop(pipe.unwrap());
}

#[test]
fn a_pipeline_that_cannot_start_reports_its_error_as_an_event() {
    crate::init().unwrap();
    let dir = tempfile::tempdir().unwrap();
    let (events, said) = (Arc::new(Mutex::new(Vec::new())), mpsc::channel());
    let (kept, told) = (events.clone(), Mutex::new(said.0));
    let sink = Arc::new(move |event: Event| {
        if let Event::Error(e) = event {
            kept.lock().unwrap().push(e);
            let _ = told.lock().unwrap().send(());
        }
    });
    let pipe =
        Pipe::start(pipeline(&dir.path().join("missing")), (String::new(), Shared::default()), sink, false);
    let pipe = pipe.expect("starting does not wait for the state change");
    said.1.recv_timeout(Duration::from_secs(5)).expect("no error event");
    assert!(events.lock().unwrap()[0].starts_with("cannot start playback"), "{:?}", events.lock().unwrap());
    drop(pipe);
}
