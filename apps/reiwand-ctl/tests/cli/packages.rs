use super::*;

#[test]
fn provider_and_package_commands_parse() {
    let wait = r#"wait: Wait { wait: true, json: true }"#;
    let cases = [
        ("provider ls", "Provider(Ls { json: false })".into()),
        ("provider add photos immich server=https://photos.example.org album=a1 --secret-stdin", r#"Provider(Add { id: "photos", kind: "immich", options: ["server=https://photos.example.org", "album=a1"], no_secret: false, secret_stdin: true })"#.to_string()),
        ("provider add daily bing --no-secret", r#"Provider(Add { id: "daily", kind: "bing", options: [], no_secret: true, secret_stdin: false })"#.into()),
        ("provider set photos album b2", r#"Provider(Set { id: "photos", key: "album", value: "b2" })"#.into()),
        ("provider secret photos", r#"Provider(Secret { id: "photos", secret_stdin: false })"#.into()),
        ("provider store file", r#"Provider(Store { store: Some("file") })"#.into()),
        ("provider store", "Provider(Store { store: None })".into()),
        ("provider forget-secret photos", r#"Provider(ForgetSecret { id: "photos" })"#.into()),
        ("provider sync --wait --json", format!("Provider(Sync {{ id: None, {wait} }})")),
        ("provider wallhaven add art --sorting random --ratios 16x9,landscape --colors 660000 --no-secret", r#"Provider(Wallhaven(Add { id: "art", filters: Filters { query: None, link: None, categories: None, purity: None, sorting: Some("random"), order: None, top_range: None, atleast: None, resolutions: None, ratios: Some("16x9,landscape"), colors: Some("660000"), similar: None, tag: None, uploader: None, collection: None, page: None, pages: None, max_items: None, refresh: None, cache_mb: None }, no_secret: true, secret_stdin: false }))"#.into()),
        ("provider wallhaven reseed art --wait --json", format!(r#"Provider(Wallhaven(Reseed {{ id: "art", {wait} }}))"#)),
        ("provider wallhaven collections art --user alice --json", r#"Provider(Wallhaven(Collections { id: "art", user: Some("alice"), json: true }))"#.into()),
        ("provider rm photos --purge", r#"Provider(Rm { id: "photos", purge: true })"#.into()),
        ("provider clear-cache photos", r#"Provider(ClearCache { id: "photos" })"#.into()),
        ("remote ls", "Remote(Ls { json: false })".into()),
        ("remote add https://example.org/repo --trust-certificate ab --wait --json", format!(r#"Remote(Add {{ url: "https://example.org/repo", trust_certificate: Some("ab"), {wait} }})"#)),
        ("remote refresh 0123abcd", r#"Remote(Refresh { repo: Some("0123abcd"), wait: Wait { wait: false, json: false } })"#.into()),
        ("remote rm 0123abcd --uninstall", r#"Remote(Rm { repo: "0123abcd", uninstall: true })"#.into()),
        ("pkg search dawn --limit 5", r#"Pkg(Search { query: "dawn", page: Page { offset: 0, limit: 5 }, json: false })"#.into()),
        ("pkg preview org.example.dawn", r#"Pkg(Preview { spec: "org.example.dawn", animated: false })"#.into()),
        (
            "pkg preview org.example.dawn --animated",
            r#"Pkg(Preview { spec: "org.example.dawn", animated: true })"#.into(),
        ),
        ("pkg install 0123abcd/org.example.dawn@1.0.0 --allow-stale --downgrade --wait --json", format!(r#"Pkg(Install {{ spec: "0123abcd/org.example.dawn@1.0.0", allow_stale: true, downgrade: true, {wait} }})"#)),
        ("pkg upgrade", r#"Pkg(Upgrade { allow_stale: false, wait: Wait { wait: false, json: false } })"#.into()),
        ("pkg uninstall org.example.dawn --version 1.0.0", r#"Pkg(Uninstall { id: "org.example.dawn", version: "1.0.0" })"#.into()),
        ("pkg ls --json", "Pkg(Ls { json: true })".into()),
    ];
    for (line, debug) in cases {
        assert_eq!(parsed(line), debug, "{line}");
    }
}
