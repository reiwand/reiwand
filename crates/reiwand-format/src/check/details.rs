use super::broken;
use crate::meta::{Content, Credit, Links};
use crate::names::safe;
use crate::origin::Origin;
use crate::{Display, Error, Kind, Manifest, Playback};
use reiwand_scene::Control;
use std::collections::HashSet;

const ACCEPTED: [&str; 3] = ["image", "video", "audio"];

impl Manifest {
    pub(super) fn detail_faults(&self) -> Vec<Error> {
        let (content, origin) = (self.content.as_ref(), self.origin.as_ref());
        let credits = self.credits.len() <= 64 && self.credits.iter().all(Credit::valid);
        let mut lower = HashSet::new();
        let unique = self.properties.keys().all(|id| lower.insert(id.to_lowercase()));
        let combo = |c: &Control| matches!(c, Control::Combo { options, .. } if options.len() > 64);
        let options = !self.properties.values().any(|p| combo(&p.control));
        let sounds = if self.kind == Kind::Web { 3 } else { 2 };
        let accept = |c: &Control| match c {
            Control::File { accept, .. } => accept.iter().all(|a| ACCEPTED[..sounds].contains(&a.as_str())),
            Control::Folder { accept, .. } => accept.iter().all(|a| ACCEPTED[..2].contains(&a.as_str())),
            _ => true,
        };
        let accepted = self.properties.values().all(|p| accept(&p.control));
        let limits = self.properties.len() <= crate::web::MAX_PROPERTIES && self.presets.len() <= 64;
        let plain = self.authors.iter().chain(&self.tags).all(|t| safe(t));
        let mut out = self.missing();
        out.extend(broken(&[
            ("authors", plain, "authors and tags have no < or >"),
            (
                "content.descriptors",
                content.is_none_or(Content::valid),
                "lists each reason once, one at least for mature",
            ),
            (
                "origin.derived_from",
                origin.is_none_or(Origin::valid),
                "derived packages credit 1 to 64 works by author without < or >, original ones none",
            ),
            (
                "origin.provider",
                origin.is_none_or(Origin::sourced),
                "provider packages name their provider with a name of [a-z0-9-], https:// addresses and a \
                credit without < or >; others name none",
            ),
            (
                "credits",
                credits,
                "at most 64, each with 1 to 256 paths, an SPDX license and an attribution without < or >",
            ),
            (
                "links",
                self.links.as_ref().is_none_or(Links::valid),
                "expected https:// addresses of 512 characters at most",
            ),
            ("properties", limits, "at most 512 properties and 64 presets"),
            ("properties", accepted, "files and folders accept image or video, and the files of a web page also audio"),
            (
                "playback",
                self.playback.as_ref().is_none_or(Playback::valid),
                "speed is 0.1 to 4, start and end 0 to 3600 s with end after start, volume 0 to 1, max_fps 1 to 240",
            ),
            (
                "display",
                self.display.as_ref().is_none_or(Display::valid),
                "zoom is 1 to 8, position two numbers of -1 to 1 and colors #rrggbb",
            ),
            (
                "properties",
                unique && options,
                "ids differ in more than case and combos have 64 options at most",
            ),
        ]));
        out.extend(self.check_texts().err());
        out
    }
}
