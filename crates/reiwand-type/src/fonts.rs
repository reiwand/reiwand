use ab_glyph::{Font, FontArc, FontRef, FontVec};
use reiwand_scene::Scene;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

pub use reiwand_scene::MAX_FONT;

pub struct Fonts {
    packaged: HashMap<String, FontArc>,
    system: HashMap<String, Option<FontArc>>,
    holders: HashMap<char, Option<fontdb::ID>>,
    faces: HashMap<fontdb::ID, Option<FontArc>>,
}

const HOST_FONTS: [&str; 3] = ["/run/host/fonts", "/run/host/local-fonts", "/run/host/user-fonts"];

fn database() -> &'static fontdb::Database {
    static DB: OnceLock<fontdb::Database> = OnceLock::new();
    DB.get_or_init(|| {
        let mut db = fontdb::Database::new();
        db.load_system_fonts();
        for dir in HOST_FONTS.iter().map(std::path::Path::new).filter(|d| d.is_dir()) {
            let within = |f: &fontdb::FaceInfo| match &f.source {
                fontdb::Source::File(path) | fontdb::Source::SharedFile(path, _) => path.starts_with(dir),
                fontdb::Source::Binary(_) => false,
            };
            if !db.faces().any(within) {
                db.load_fonts_dir(dir);
            }
        }
        let has =
            |db: &fontdb::Database, name: &str| db.faces().any(|f| f.families.iter().any(|(n, _)| n == name));
        let pick =
            |db: &fontdb::Database, names: &[&str]| names.iter().find(|n| has(db, n)).map(|n| n.to_string());
        if let Some(name) = pick(&db, &["DejaVu Sans", "Noto Sans", "Roboto", "Liberation Sans", "Cantarell"])
        {
            db.set_sans_serif_family(name);
        }
        if let Some(name) = pick(&db, &["DejaVu Serif", "Noto Serif", "Liberation Serif", "Droid Serif"]) {
            db.set_serif_family(name);
        }
        if let Some(name) =
            pick(&db, &["DejaVu Sans Mono", "Noto Sans Mono", "Liberation Mono", "Droid Sans Mono"])
        {
            db.set_monospace_family(name);
        }
        db
    })
}

fn plain_first(db: &fontdb::Database) -> &'static [fontdb::ID] {
    static ORDER: OnceLock<Vec<fontdb::ID>> = OnceLock::new();
    ORDER.get_or_init(|| {
        let mut faces: Vec<&fontdb::FaceInfo> = db.faces().collect();
        faces.sort_by_key(|f| (f.style != fontdb::Style::Normal, f.weight.0.abs_diff(400), f.index));
        faces.into_iter().map(|f| f.id).collect()
    })
}

fn holder(c: char) -> Option<fontdb::ID> {
    let db = database();
    let has = |id: &&fontdb::ID| {
        db.with_face_data(**id, |data, index| {
            FontRef::try_from_slice_and_index(data, index).is_ok_and(|f| f.glyph_id(c).0 != 0)
        }) == Some(true)
    };
    plain_first(db).iter().find(has).copied()
}

fn load(id: fontdb::ID) -> Option<FontArc> {
    database()
        .with_face_data(id, |data, index| FontVec::try_from_vec_and_index(data.to_vec(), index).ok())?
        .map(FontArc::new)
}

fn system(name: &str) -> Option<FontArc> {
    let db = database();
    let family = match name {
        "" | "sans-serif" => fontdb::Family::SansSerif,
        "serif" => fontdb::Family::Serif,
        "monospace" => fontdb::Family::Monospace,
        name => fontdb::Family::Name(name),
    };
    let query = fontdb::Query { families: &[family, fontdb::Family::SansSerif], ..Default::default() };
    let id = db.query(&query).or_else(|| db.faces().next().map(|f| f.id))?;
    db.with_face_data(id, |data, index| FontVec::try_from_vec_and_index(data.to_vec(), index).ok())?
        .map(FontArc::new)
}

pub fn font(data: &[u8], face: u32) -> Option<FontArc> {
    let packed = data.starts_with(b"wOF2");
    let declared = data.get(16..20).map_or(0, |b| u32::from_be_bytes([b[0], b[1], b[2], b[3]]) as usize);
    if data.len() > MAX_FONT || (packed && (declared > MAX_FONT || !crate::woff2::fits(data))) {
        return None;
    }
    let data = match packed {
        true => {
            std::panic::catch_unwind(|| woff2_patched::convert_woff2_to_ttf(&mut &data[..])).ok()?.ok()?
        }
        false => data.to_vec(),
    };
    FontVec::try_from_vec_and_index(data, face).ok().map(FontArc::new)
}

impl Fonts {
    pub fn new(scene: &Scene, files: &HashMap<String, Arc<Vec<u8>>>) -> Fonts {
        let faces = files.iter().map(|(id, data)| {
            (id.as_str(), scene.assets.get(id).and_then(|a| a.face).unwrap_or(0), data.as_slice())
        });
        Fonts::from_faces(faces)
    }

    pub fn from_faces<'a>(faces: impl IntoIterator<Item = (&'a str, u32, &'a [u8])>) -> Fonts {
        let load = |(id, face, data): (&str, u32, &[u8])| {
            let found = font(data, face);
            if found.is_none() {
                tracing::warn!(font = id, "the font cannot be read and the text uses another one");
            }
            Some((id.to_owned(), found?))
        };
        let packaged = faces.into_iter().filter_map(load).collect();
        Fonts { packaged, system: HashMap::new(), holders: HashMap::new(), faces: HashMap::new() }
    }

    pub fn add(&mut self, key: &str, data: &[u8], face: u32) -> bool {
        let found = font(data, face);
        let ok = found.is_some();
        if let Some(f) = found {
            self.packaged.insert(key.to_owned(), f);
        }
        ok
    }

    pub fn has(&self, key: &str) -> bool {
        self.packaged.contains_key(key)
    }

    fn one(&mut self, name: &str) -> Option<FontArc> {
        if let Some(font) = self.packaged.get(name) {
            return Some(font.clone());
        }
        self.system.entry(name.to_owned()).or_insert_with(|| system(name)).clone()
    }

    pub fn chain(&mut self, font: Option<&str>, fallback: &[String], text: &str) -> Vec<FontArc> {
        let names = std::iter::once(font.unwrap_or_default()).chain(fallback.iter().map(String::as_str));
        let mut found: Vec<FontArc> = names.filter_map(|n| self.one(n)).collect();
        found.extend(self.one(""));
        let (mut added, mut seen) = (Vec::new(), vec![0u64; (char::MAX as usize >> 6) + 1]);
        for c in text.chars().filter(|c| !c.is_whitespace() && !c.is_control() && first(&mut seen, *c)) {
            if found.iter().any(|f| f.glyph_id(c).0 != 0) {
                continue;
            }
            let Some(id) = *self.holders.entry(c).or_insert_with(|| holder(c)) else { continue };
            if let Some(face) =
                self.faces.entry(id).or_insert_with(|| load(id)).clone().filter(|_| !added.contains(&id))
            {
                added.push(id);
                found.push(face);
            }
        }
        found
    }
}

fn first(seen: &mut [u64], c: char) -> bool {
    let (word, bit) = (&mut seen[c as usize >> 6], 1u64 << (c as u32 & 63));
    let new = *word & bit == 0;
    *word |= bit;
    new
}

pub fn families() -> Vec<String> {
    let mut names: Vec<String> =
        database().faces().filter_map(|f| f.families.first().map(|(n, _)| n.clone())).collect();
    names.sort_unstable_by_key(|n| n.to_lowercase());
    names.dedup();
    names
}

pub fn installed(name: &str) -> bool {
    database().faces().any(|f| f.families.iter().any(|(n, _)| n == name))
}

#[cfg(test)]
#[path = "fonts_tests.rs"]
mod tests;
