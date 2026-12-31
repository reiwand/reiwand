use super::super::output::Output;
use crate::timed::Pending;
use std::collections::HashMap;
use std::time::Instant;

fn visible(output: &Output, fading: Option<Instant>) -> bool {
    let whole = output.fade.is_none() && !output.missing_frame;
    let page = output.shown.content.page().is_some();
    fading.is_some() || (whole && (!page || output.shown.image.is_some()))
}

pub(super) fn presented(
    timed: &mut HashMap<String, Pending>,
    name: &str,
    output: &Output,
    fading: Option<Instant>,
) -> Option<String> {
    let ready = timed.get(name).is_some_and(Pending::arrived) && visible(output, fading);
    let timed = ready.then(|| timed.remove(name)).flatten()?;
    Some(timed.line(name, fading, Instant::now()))
}

#[cfg(test)]
mod tests {
    use super::super::super::Content;
    use super::super::super::output::{Shown, Sink};
    use super::*;
    use reiwand_core::Fit;

    fn color() -> Shown {
        let (content, fit, background) = (Content::Color, Fit::Stretch, [0; 3]);
        let (image, transition, uv, relief, scene) = (None, None, None, None, None);
        Shown { content, fit, background, image, transition, uv, relief, scene, tone: Default::default() }
    }

    fn asked() -> HashMap<String, Pending> {
        let _asking = crate::timed::ask();
        let change = crate::timed::sent("color", || None).unwrap();
        HashMap::from([("DP-1".to_owned(), Pending::taken(*change, Instant::now()))])
    }

    #[test]
    fn a_change_is_reported_once_by_the_first_frame_that_holds_the_new_wallpaper() {
        let mut output = Output::new((16, 9), color(), Sink::Stream(None), 60);
        let mut timed = asked();
        assert_eq!(presented(&mut timed, "DP-1", &output, None), None, "reported before it arrived");
        timed.get_mut("DP-1").unwrap().arrive(Instant::now());
        output.fade = Some((color(), None));
        assert_eq!(presented(&mut timed, "DP-1", &output, None), None, "reported while the old one shows");
        output.fade = None;
        output.missing_frame = true;
        assert_eq!(presented(&mut timed, "DP-1", &output, None), None, "reported without a video frame");
        let line = presented(&mut timed, "DP-1", &output, Some(Instant::now())).unwrap();
        assert!(line.starts_with("wallpaper changed: output=DP-1 item=- kind=color total_ms="), "{line}");
        assert!(!line.contains("transition_ms=none"), "{line}");
        assert_eq!(presented(&mut timed, "DP-1", &output, Some(Instant::now())), None, "reported twice");
        let mut timed = asked();
        timed.get_mut("DP-1").unwrap().arrive(Instant::now());
        output.missing_frame = false;
        let line = presented(&mut timed, "DP-1", &output, None).unwrap();
        assert!(line.contains("transition_ms=none"), "{line}");
    }
}
