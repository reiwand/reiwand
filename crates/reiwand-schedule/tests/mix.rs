use chrono::{DateTime, TimeZone, Utc};
use reiwand_schedule::{Order, Playlist, PlaylistState, Share};
use std::collections::HashSet;
use std::path::PathBuf;
use std::time::Duration;

fn mix(shares: &[(usize, u32)], order: Order) -> Playlist {
    let items = shares
        .iter()
        .enumerate()
        .flat_map(|(s, (len, _))| (0..*len).map(move |i| PathBuf::from(format!("/{s}/{i}"))))
        .collect();
    let shares = shares.iter().map(|(len, weight)| Share { len: *len, weight: *weight }).collect();
    Playlist { id: "p".into(), items, order, interval: Duration::from_secs(600), per_output: false, shares }
}

fn t0() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap()
}

fn source(path: &std::path::Path) -> usize {
    path.to_str().unwrap()[1..].split('/').next().unwrap().parse().unwrap()
}

fn shown(state: &mut PlaylistState, p: &Playlist, steps: usize) -> Vec<PathBuf> {
    let mut seen = vec![state.current(p).unwrap().to_path_buf()];
    for _ in 1..steps {
        seen.push(state.advance(p, t0()).unwrap().to_path_buf());
    }
    seen
}

#[test]
fn turns_follow_the_weights_three_to_one() {
    for order in [Order::Sequential, Order::Shuffle] {
        let p = mix(&[(240, 3), (37, 1)], order);
        let seen = shown(&mut PlaylistState::new(7), &p, 400);
        let first = seen.iter().filter(|s| source(s) == 0).count();
        assert_eq!(first, 300, "{order:?}: {first} of 400 turns came from the weight-3 source");
        for window in seen.chunks(4) {
            assert_eq!(window.iter().filter(|s| source(s) == 0).count(), 3, "{order:?}: not 3 of each 4");
        }
    }
}

#[test]
fn each_source_shows_all_its_items_before_repeating_one() {
    for order in [Order::Sequential, Order::Shuffle] {
        let p = mix(&[(5, 2), (3, 1)], order);
        let seen = shown(&mut PlaylistState::new(11), &p, 90);
        for s in 0..2 {
            let mine: Vec<&PathBuf> = seen.iter().filter(|p| source(p) == s).collect();
            let len = [5, 3][s];
            for pass in mine.chunks(len).filter(|c| c.len() == len) {
                let distinct: HashSet<_> = pass.iter().collect();
                assert_eq!(distinct.len(), len, "{order:?}: source {s} repeated an item within its cycle");
            }
        }
    }
}

#[test]
fn a_source_with_nothing_to_show_gives_its_turns_to_the_others() {
    let p = mix(&[(4, 3), (0, 5), (2, 1)], Order::Sequential);
    assert!(p.mixed());
    let seen = shown(&mut PlaylistState::new(3), &p, 40);
    assert!(seen.iter().all(|s| source(s) != 1));
    assert_eq!(seen.iter().filter(|s| source(s) == 0).count(), 30, "the empty source's turns went astray");
    let alone = mix(&[(4, 3), (0, 5)], Order::Shuffle);
    assert!(!alone.mixed(), "one source left is no mix");
    assert_eq!(alone.turns(), 4);
}

#[test]
fn going_back_retraces_a_mix_and_a_saved_state_continues_it() {
    let p = mix(&[(6, 2), (4, 1)], Order::Shuffle);
    let mut state = PlaylistState::new(5);
    let forward = shown(&mut state, &p, 25);
    let mut backward = vec![state.current(&p).unwrap().to_path_buf()];
    for _ in 1..25 {
        backward.push(state.back(&p, t0()).unwrap().to_path_buf());
    }
    backward.reverse();
    assert_eq!(forward, backward);
    let saved: PlaylistState = serde_json::from_str(&serde_json::to_string(&state).unwrap()).unwrap();
    let (mut a, mut b) = (state, saved);
    assert_eq!(shown(&mut a, &p, 30), shown(&mut b, &p, 30));
}

#[test]
fn seeking_an_item_of_a_mix_lands_on_it() {
    let p = mix(&[(6, 2), (4, 1)], Order::Shuffle);
    let mut state = PlaylistState::new(9);
    state.seek(&p, 8);
    assert_eq!(state.current(&p), Some(p.items[8].as_path()));
}

#[test]
fn a_playlist_of_one_source_keeps_its_old_order() {
    let mut one = mix(&[(9, 4)], Order::Shuffle);
    let mut plain = one.clone();
    plain.shares.clear();
    let (mut a, mut b) = (PlaylistState::new(2), PlaylistState::new(2));
    assert_eq!(shown(&mut a, &one, 20), shown(&mut b, &plain, 20));
    one.shares.push(Share { len: 0, weight: 1 });
    assert_eq!(one.turns(), 9);
}
