use super::{literals, qml_files};
use std::path::Path;

fn said(text: &str) -> Vec<&str> {
    let plain = [".tr(", "i18n("].into_iter().flat_map(|call| literals(text, call));
    let in_context = [".trc(", "i18nc("].into_iter().flat_map(|call| {
        text.split(call).skip(1).filter_map(|rest| {
            let after = rest.strip_prefix('"')?.split_once('"')?.1;
            after.trim_start_matches([',', ' ']).strip_prefix('"')?.split('"').next()
        })
    });
    plain.chain(in_context).collect()
}

#[test]
fn the_interface_calls_a_list_a_list() {
    let tray = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../integrations/plasma-tray/contents/ui");
    let mut files = qml_files();
    for entry in std::fs::read_dir(tray).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        files.push((format!("tray {name}"), std::fs::read_to_string(&path).unwrap_or_default()));
    }
    for (name, text) in files.iter() {
        for found in said(text) {
            assert!(!found.to_lowercase().contains("playlist"), "{name} says playlist: {found:?}");
        }
    }
}

#[test]
fn every_disabled_option_of_a_menu_says_why() {
    let read = |name: &str| {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("qml").join(name);
        std::fs::read_to_string(path).unwrap()
    };
    let menus = ["BrowseMenu", "CreateMenu", "LibraryChosen", "LibraryMenu", "PlaylistAddSource"];
    for name in menus {
        let text = read(&format!("{name}.qml"));
        let mut seen = 0;
        for (at, _) in text.match_indices("\"off\":") {
            let start = text[..at].rfind('{').unwrap();
            let end = at + text[at..].find('}').unwrap();
            assert!(text[start..end].contains("\"reason\":"), "{name}: a disabled option does not say why");
            seen += 1;
        }
        assert!(seen > 0, "{name} has no disabled option to check");
    }
}
