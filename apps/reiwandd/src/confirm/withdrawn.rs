use super::tests::{connect, hub, notifications, private_bus, show};
use super::*;

#[tokio::test]
async fn a_question_whose_scene_is_no_longer_shown_is_taken_back_and_asked_again_later() {
    let Some(bus) = private_bus() else { return };
    let ((_server, mut asked), client) = (notifications(&bus.1).await, connect(&bus.1).await);
    let dir = tempfile::tempdir().unwrap();
    let (scene, hub, path) = ("org.example.gone", hub(), dir.path().join("inputs.json"));
    let package = || (scene.to_owned(), "sha256:aa".to_owned(), "Gone".to_owned());
    show(&hub, scene, "DP-1", "sha256:aa");
    let _ = grant(&client, hub.clone(), path.clone(), package(), Input::Audio).await;
    asked.recv().await.unwrap();
    assert!(questions().0.contains_key(scene), "the open question is not reported");
    withdraw(scene);
    let (closed, _) = tokio::time::timeout(Duration::from_secs(10), asked.recv()).await.unwrap().unwrap();
    assert_eq!(closed, "closed 7", "the notification of a scene no longer shown stays open");
    let start = Instant::now();
    while lock(&ASKED).contains_key(&(scene.to_owned(), Input::Audio)) {
        assert!(
            start.elapsed() < Duration::from_secs(10),
            "the question of a scene no longer shown stays open"
        );
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let (asking, quiet) = questions();
    assert!(
        !asking.contains_key(scene) && !quiet.contains_key(scene),
        "a taken back question rests or stays open"
    );
    assert!(
        lock(&hub.control).grants.is_empty() && lock(&hub.control).declined.is_empty(),
        "it was answered"
    );
    let _ = grant(&client, hub.clone(), path.clone(), package(), Input::Audio).await;
    asked.recv().await.expect("the scene shown again is not asked about again");
}

#[tokio::test]
async fn a_question_taken_back_before_it_is_shown_never_opens() {
    let Some(bus) = private_bus() else { return };
    let ((_server, mut asked), client) = (notifications(&bus.1).await, connect(&bus.1).await);
    let dir = tempfile::tempdir().unwrap();
    let (scene, hub, path) = ("org.example.early", hub(), dir.path().join("inputs.json"));
    let package = (scene.to_owned(), "sha256:aa".to_owned(), "Early".to_owned());
    show(&hub, scene, "DP-1", "sha256:aa");
    let _ = grant(&client, hub.clone(), path.clone(), package, Input::Audio).await;
    withdraw(scene);
    let start = Instant::now();
    while lock(&ASKED).contains_key(&(scene.to_owned(), Input::Audio)) {
        assert!(start.elapsed() < Duration::from_secs(10), "the question taken back early stays open");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let opened = tokio::time::timeout(Duration::from_millis(300), asked.recv()).await;
    assert!(opened.is_err(), "a notification opened for a scene no longer shown: {opened:?}");
}

#[tokio::test]
async fn a_question_started_for_a_scene_that_left_meanwhile_never_opens() {
    let Some(bus) = private_bus() else { return };
    let ((_server, mut asked), client) = (notifications(&bus.1).await, connect(&bus.1).await);
    let dir = tempfile::tempdir().unwrap();
    let (scene, hub, path) = ("org.example.left", hub(), dir.path().join("inputs.json"));
    let package = (scene.to_owned(), "sha256:aa".to_owned(), "Left".to_owned());
    assert!(open(&(scene.to_owned(), Input::Audio), Instant::now()).unwrap());
    start(&client, hub.clone(), path, package, vec![Input::Audio]);
    let begun = Instant::now();
    while lock(&ASKED).contains_key(&(scene.to_owned(), Input::Audio)) {
        assert!(begun.elapsed() < Duration::from_secs(10), "the question of a scene that left stays open");
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let opened = tokio::time::timeout(Duration::from_millis(300), asked.recv()).await;
    assert!(opened.is_err(), "a notification opened for a scene no longer shown: {opened:?}");
}
