use super::{Input, SceneInputs, hub};
use crate::compositor::lock;
use std::collections::{BTreeMap, BTreeSet};

pub(crate) fn needs(
    output: &str,
    (scene, title, key): (&str, &str, &str),
    [audio, pointer, clicks, network, rgb, media]: [bool; 6],
    declared: BTreeSet<Input>,
) {
    let Some(hub) = hub() else { return };
    let (scene, title, key, granted) = (scene.into(), title.into(), key.into(), BTreeSet::new());
    let (without, undecided) = (BTreeSet::new(), BTreeSet::new());
    let mut need = SceneInputs {
        scene,
        audio,
        pointer,
        clicks,
        network,
        rgb,
        media,
        title,
        key,
        granted,
        without,
        undecided,
        declared,
    };
    need.declared.extend(need.wanted());
    let wants = !need.declared.is_empty();
    let (changed, left) = record(&mut lock(&hub.control).shown, output, wants.then_some(need));
    left.inspect(|scene| crate::confirm::withdraw(scene));
    if changed {
        hub.poke.notify_one();
        (hub.changed)();
    }
}

pub(crate) fn record(
    shown: &mut BTreeMap<String, SceneInputs>,
    output: &str,
    need: Option<SceneInputs>,
) -> (bool, Option<String>) {
    let (changed, before) = match need {
        Some(need) => {
            let old = shown.insert(output.into(), need.clone());
            (old.as_ref() != Some(&need), old)
        }
        None => {
            let old = shown.remove(output);
            (old.is_some(), old)
        }
    };
    let left = before.map(|old| old.scene).filter(|old| shown.values().all(|s| s.scene != *old));
    (changed, left)
}
