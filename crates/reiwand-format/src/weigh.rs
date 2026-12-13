use crate::Facts;
use reiwand_core::message::{Message, said};
use reiwand_scene::{Quality, Scene};

pub fn weigh(facts: &mut Facts, scene: &Scene) {
    facts.heavy = scene.heavy_cost().map(|(cost, budget)| {
        let layers: Vec<String> =
            scene.heaviest(Quality::Q2, 3).iter().map(|(id, units)| format!("{id} ({units:.1})")).collect();
        (format!("{cost:.1}"), budget.to_string(), layers.join(", "))
    });
    facts.unclamped = scene.unclamped();
}

pub(crate) fn told(facts: &Facts) -> impl Iterator<Item = Message> + '_ {
    facts.unclamped.iter().map(|(system, value)| {
        said(
            "format.unclamped",
            "the particles of %1 are drawn smaller because %2 follows a value without a clamp, which the cost of the scene counts at its largest; give it a clamp whose top is the most it should reach",
            &[system, value],
        )
    })
}
