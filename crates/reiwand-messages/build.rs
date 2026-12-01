use std::path::PathBuf;
use std::{env, fs};

fn main() {
    let linguas = fs::read_to_string("../../po/LINGUAS").unwrap();
    let mut langs: Vec<_> =
        linguas.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    langs.sort();
    let catalogs: String =
        (langs.iter().map(|lang| (lang, PathBuf::from("../../po").join(lang).join("reiwand-messages.po"))))
            .filter(|(_, po)| po.is_file())
            .map(|(lang, po)| {
                println!("cargo::rerun-if-changed={}", po.display());
                format!("({lang:?}, include_str!({:?})),", po.canonicalize().unwrap())
            })
            .collect();
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("catalogs.rs"), format!("&[{catalogs}]"))
        .unwrap();
    println!("cargo::rerun-if-changed=../../po/LINGUAS");
}
