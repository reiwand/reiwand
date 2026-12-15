use super::*;

pub(super) struct Playlists(pub(super) Log);

#[zbus::interface(name = "io.github.reiwand.Playlists1")]
impl Playlists {
    fn get(&self, playlist: String, offset: u32, limit: u32) -> String {
        self.0.push(format!("Get {playlist} {offset} {limit}"));
        let rules = json!({"order": "sequential", "interval": "30m", "at": [], "days": [], "synced": false,
            "resume": true, "advance_while_paused": false, "skip_videos_on_battery": false, "transition_ms": null});
        let source = |kind: &str, value: &str, weight: u32, count: u32| json!({"kind": kind, "value": value, "weight": weight, "count": count});
        let sources = match playlist.as_str() {
            "Mixed" => json!([source("library", "tag:sea", 3, 100), source("hand", "", 1, 500)]),
            _ => json!([source("hand", "", 1, 600)]),
        };
        let info = json!({"uid": UIDS[4], "name": playlist, "query": null, "rules": rules, "count": 600,
            "outputs": [], "sources": sources});
        let item = |i: u32| {
            json!({"uid": UIDS[i as usize % 5], "kind": "image", "title": "Sea", "width": null, "height": null,
            "duration_ms": null, "color": null, "tags": [], "rating": 0, "favorite": false, "missing": false,
            "error": null, "revoked": null, "removable": true, "imported": false, "unread": false, "sound_muted": null, "sound_volume": null, "thumb": null, "package": null, "provider": null})
        };
        let items: Vec<_> = (offset..600.min(offset.saturating_add(limit))).map(item).collect();
        json!({"model": 1, "serial": 9, "playlist": info, "total": 600, "offset": offset, "items": items})
            .to_string()
    }

    fn remove_entries(&self, playlist: String, indexes: Vec<u32>, expected: Vec<String>) {
        self.0.push(format!("RemoveEntries {playlist} {indexes:?} {expected:?}"));
    }

    fn add_source(&self, playlist: String, kind: String, value: String, weight: u32) -> u32 {
        self.0.push(format!("AddSource {playlist} {kind} {value} {weight}"));
        2
    }

    fn set_source(&self, playlist: String, index: u32, value: String, weight: u32) {
        self.0.push(format!("SetSource {playlist} {index} {value} {weight}"));
    }
}

pub(super) struct Profiles(pub(super) Log);

#[zbus::interface(name = "io.github.reiwand.Profiles1")]
impl Profiles {
    fn list_presets(&self, item: String) -> String {
        self.0.push(format!("ListPresets {item}"));
        let preset = |uid: &str, name: &str| json!({"uid": uid, "item": item, "name": name, "value": {"fit": "fit", "background": null}});
        let presets = [preset(UIDS[3], "Dim: late"), preset(UIDS[4], "late")];
        json!({"model": 1, "serial": 9, "item": item, "presets": presets}).to_string()
    }

    fn delete_preset(&self, preset: String) {
        self.0.push(format!("DeletePreset {preset}"));
    }
}

pub(super) struct Inputs(pub(super) Log);

#[zbus::interface(name = "io.github.reiwand.Inputs1")]
impl Inputs {
    fn get_inputs(&self) -> String {
        let shown = |key: &str, granted: &[&str]| {
            json!({"scene": "org.example.sea", "audio": true, "pointer": false, "clicks": true, "network": false, "rgb": false, "media": false,
                "title": "Sea", "key": key, "granted": granted, "without": [], "undecided": [], "declared": ["audio", "clicks"]})
        };
        let shown = json!({"DP-1": shown("key:signer", &["audio"]), "DP-2": shown("sha256:other", &[])});
        json!({"model": 1, "serial": 9, "capturing": true, "tracking": false,
            "grants": {"org.example.sea": ["audio"]}, "shown": shown, "parallax": [], "declined": {},
            "asking": {}, "quiet": {}, "clicks": ["DP-1"], "clicking": [], "unreached": [], "gates": {},
            "media": {"listening": false, "players": 0, "playing": false, "track": false, "cover": false,
            "remote_covers": false, "using": []}})
        .to_string()
    }

    fn set_clicks(&self, output: String, on: bool) {
        self.0.push(format!("SetClicks [{output}] {on}"));
    }

    fn grant_package(&self, scene: String, key: String, input: String) -> Result<(), Failure> {
        self.0.push(format!("GrantPackage {scene} {key} {input}"));
        match key.as_str() {
            "sha256:other" => Err(Failure::Unconfirmed("the user is asked in a notification".into())),
            _ => Ok(()),
        }
    }

    fn decide(
        &self,
        scene: String,
        key: String,
        allow: Vec<String>,
        deny: Vec<String>,
    ) -> Result<(), Failure> {
        self.0.push(format!("Decide {scene} {key} {allow:?} {deny:?}"));
        match key.as_str() {
            "sha256:other" => Err(Failure::Unconfirmed("the user is asked in a notification".into())),
            _ => Ok(()),
        }
    }
}

pub(super) struct Providers(pub(super) Log);

#[zbus::interface(name = "io.github.reiwand.Providers1")]
impl Providers {
    fn add(&self, id: String, kind: String, options: HashMap<String, String>, secret: String) -> String {
        let options: BTreeMap<_, _> = options.into_iter().collect();
        self.0.push(format!("Add {id} {kind} {options:?} [{secret}]"));
        UIDS[0].into()
    }

    fn clear_cache(&self, id: String) -> Result<(), Failure> {
        self.0.push(format!("ClearCache {id}"));
        match id.as_str() {
            "nas" => Ok(()),
            _ => Err(Failure::NotFound(format!("provider {id:?} not found"))),
        }
    }

    fn inspect_plugin(&self, path: String) -> String {
        self.0.push(format!("InspectPlugin {path}"));
        let secret = json!({"label": "API key", "header": "Authorization", "hosts": ["api.example.org"], "required": false});
        let plugin = json!({"id": "gallery", "kind": "plugin:gallery", "version": "1.1.0", "title": "Gallery",
            "license": "CC0-1.0", "hosts": ["api.example.org", "cdn.example.org"], "secret": secret, "sources": [], "error": null});
        json!({"model": 1, "plugin": plugin, "installed": "1.0.0", "step": "newer", "added_hosts": ["cdn.example.org"],
            "secret_changed": false, "token": "t0k"})
        .to_string()
    }

    fn install_plugin(&self, path: String, token: String) -> Result<String, Failure> {
        self.0.push(format!("InstallPlugin {path} {token}"));
        Ok("plugin:gallery".into())
    }

    fn list_plugins(&self) -> String {
        let plugin = json!({"id": "gallery", "kind": "plugin:gallery", "version": "1.0.0", "title": "Gallery",
            "license": "CC0-1.0", "hosts": ["api.example.org"], "secret": null, "sources": ["art"], "error": null});
        json!({"model": 1, "serial": 9, "plugins": [plugin]}).to_string()
    }

    fn remove_plugin(&self, id: String) -> Result<(), Failure> {
        self.0.push(format!("RemovePlugin {id}"));
        Err(Failure::Conflict(format!("the provider plugin {id} is the provider of art: remove them first")))
    }

    fn set_secret_store(&self, store: String) {
        self.0.push(format!("SetSecretStore {store}"));
    }

    fn list(&self) -> String {
        let nas = json!({"id": "nas", "kind": "webdav", "options": {"url": "http://nas.example.org/dav"},
            "source": null, "state": "idle", "has_secret": true, "hosts": ["nas.example.org"], "items": 0,
            "cache_bytes": 0, "last_sync": null, "next_sync": null, "last_error": null, "job": null,
            "orphan_secret": false, "plain_http": true, "offline": false});
        json!({"model": 1, "serial": 9, "providers": [nas], "store": "file", "keyring_found": false})
            .to_string()
    }
}

pub(super) struct Repos(pub(super) Log);

#[zbus::interface(name = "io.github.reiwand.Repos1")]
impl Repos {
    fn install(&self, spec: String, allow_stale: bool, allow_downgrade: bool) -> Result<u64, Failure> {
        self.0.push(format!("Install {spec} {allow_stale} {allow_downgrade}"));
        match allow_stale {
            true => Ok(5),
            false => Err(Failure::Stale("repository 01234567 is stale: its signed index has expired".into())),
        }
    }

    fn list_installed(&self) -> String {
        let package = |repo: &str, id: &str| {
            json!({"repo_id": repo, "id": id, "version": "1.0.0", "sha256": "ab", "size": 1, "signer": null,
            "revoked": null, "item": null, "update": "1.1.0", "changes": "", "missing": [], "asks": []})
        };
        let packages = [
            package("0123456789abcdef", "org.example.dawn"),
            package("fedcba9876543210", "org.example.dusk"),
        ];
        json!({"model": 1, "serial": 9, "packages": packages}).to_string()
    }

    fn browse(&self, query: String, offset: u32, limit: u32) -> String {
        self.0.push(format!("Browse {query} {offset} {limit}"));
        let package = json!({"repo_id": "0123456789abcdef", "repo_name": "Example wallpapers", "id": query,
            "author": null, "version": "1.0.0", "kind": "image", "title": "Dawn", "description": "", "tags": [],
            "license": "CC0-1.0", "authors": [], "size": 1, "published": 0, "preview": false,
            "versions": ["1.0.0"], "installed": [], "update": false, "animated": false, "content": null,
            "photosensitive": null, "facets": [], "asks": [], "flash_disabled": false, "changes": "",
            "revealed": false, "featured": false});
        json!({"model": 1, "serial": 9, "query": query, "total": 1, "offset": 0, "hidden": 0, "packages": [package]})
            .to_string()
    }
}
