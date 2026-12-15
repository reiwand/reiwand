mod access;
mod account;
mod admin;
mod admin_repos;
mod admin_repos_page;
mod approval;
mod assets;
mod audit_page;
mod auth;
mod authors;
mod backup;
mod band;
mod cases;
mod catalog;
mod certs;
mod checks;
mod closed;
mod config;
mod creds;
mod db;
mod device;
mod discovery;
mod door;
mod entry;
mod erase;
mod error;
mod explore;
mod featuring;
mod frame;
mod health;
mod hiding;
mod http;
mod icons;
mod invitation;
mod invite;
mod jobs;
pub mod lan;
mod lang;
mod layout;
mod legal;
mod lost;
mod mail;
mod me;
mod members;
mod mod_case;
mod mod_form;
mod mod_more;
mod mod_newer;
mod mod_page;
mod mod_remove;
mod mod_tools;
mod moderation;
mod naming;
mod net;
mod own;
mod package_page;
mod package_tools;
mod pages;
mod people;
mod policies;
mod repo;
mod repo_delete;
mod repos;
mod result;
mod review;
mod said;
mod scope;
mod seal;
mod served;
mod serving;
mod session_copy;
pub mod settings;
mod setup;
mod signup;
#[cfg(test)]
mod tests;
mod ui;
mod units;
mod upload;
mod validate;
mod visibility;
mod votes;
mod web;

pub use backup::{backup, restore};
pub use config::Config;
pub use lang::missed_texts;
pub use repo::{import, import_repo, init, init_repo, status, status_repo, statuses};
pub use seal::open_root;
pub use validate::check;

use axum::serve::{Listener, ListenerExt};
use std::fs::DirBuilder;
use std::net::SocketAddr;
use std::os::unix::fs::DirBuilderExt;
use std::sync::Arc;
use tokio::sync::{Mutex, Notify, Semaphore};

type St = axum::extract::State<Arc<App>>;
type Router = axum::Router<Arc<App>>;
type Reply = error::Res<axum::Json<serde_json::Value>>;

pub const VERSION: &str = match option_env!("REIWAND_VERSION") {
    Some(v) if !v.is_empty() => v,
    _ => concat!(env!("CARGO_PKG_VERSION"), "-local"),
};

pub struct App {
    pub cfg: Config,
    db: db::Db,
    repos: repos::Repos,
    limits: net::Limiter,
    clients: net::ClientLog,
    validations: Semaphore,
    hashing: Semaphore,
    dirty: Notify,
    band: band::Band,
    mail: mail::Post,
    deciding: Mutex<()>,
    pieces: upload::Pieces,
    settings: std::sync::RwLock<settings::Settings>,
    door: door::Door,
    held: std::sync::Mutex<setup::Held>,
}

impl App {
    pub fn open(cfg: Config) -> anyhow::Result<Arc<App>> {
        for dir in ["db", "blobs", "thumbs", "held", "tmp", "keys", "repos", "logs", "backups"] {
            DirBuilder::new().recursive(true).mode(0o700).create(cfg.data.join(dir))?;
        }
        let db = db::Db::open(&cfg.data.join("db/reiwand.sqlite"))?;
        let settings = db.read(|c| settings::load(c, &cfg))?;
        let band = db.read(|c| band::Band::open(c, &cfg.data));
        Ok(Arc::new(App {
            db: db.clone(),
            door: door::Door::new(&cfg, &settings.network)?,
            settings: settings.into(),
            held: Default::default(),
            repos: repos::Repos::new(db.clone(), cfg.data.clone()),
            limits: net::Limiter::new(cfg.rate_limits),
            clients: net::ClientLog::new(&cfg),
            validations: Semaphore::new(2),
            hashing: Semaphore::new(4),
            dirty: Notify::new(),
            band,
            mail: mail::Post::default(),
            deciding: Mutex::new(()),
            pieces: upload::Pieces::default(),
            cfg,
        }))
    }

    pub fn router(self: &Arc<App>) -> axum::Router {
        http::router(self.clone())
    }

    pub async fn serve<L: Listener<Addr = SocketAddr>>(self: Arc<App>, listener: L) -> anyhow::Result<()> {
        self.announce().await?;
        jobs::spawn(self.clone());
        mail::spawn(self.clone());
        let listener = listener.tap_io(|_| {});
        serving::run(listener, self.router(), shutdown()).await;
        Ok(())
    }

    pub async fn publish(self: &Arc<App>) -> anyhow::Result<Option<u64>> {
        let published = jobs::republish(self, true).await.map_err(|e| anyhow::anyhow!(e.detail))?;
        Ok(published.map(|p| p.version))
    }
}

async fn shutdown() {
    let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).ok();
    let term = async move {
        match term.as_mut() {
            Some(signal) => drop(signal.recv().await),
            None => std::future::pending().await,
        }
    };
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        () = term => {}
    }
}
