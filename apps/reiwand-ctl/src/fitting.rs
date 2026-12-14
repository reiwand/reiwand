use crate::cli::{FIT, ITEM, OUTPUT};
use crate::input::one;
use anyhow::Result;
use clap::Args;
use reiwand_client::Client;
use reiwand_core::Fit;

pub const WALLPAPER: &str = "Keep the placement with the wallpaper shown there, wherever it is shown later";
pub const FOLLOW: &str = "Let the wallpaper follow the placement of its screen again";

#[derive(Args, Debug)]
pub struct Fitting {
    #[arg(help = FIT, required_unless_present = "follow")]
    pub fit: Option<Fit>,
    #[arg(short, long, default_value = "", help = OUTPUT)]
    pub output: String,
    #[arg(long, help = WALLPAPER)]
    wallpaper: bool,
    #[arg(long, conflicts_with = "fit", help = FOLLOW)]
    follow: bool,
    #[arg(long, value_name = "ITEM", help = ITEM)]
    item: Option<String>,
}

impl Fitting {
    pub fn word(&self) -> &'static str {
        self.fit.map_or("none", Fit::as_str)
    }
}

pub async fn run(client: &Client, args: Fitting) -> Result<()> {
    if !args.wallpaper && !args.follow && args.item.is_none() {
        client.daemon.set_wallpaper("", &args.output, args.word()).await?;
        return Ok(());
    }
    let uid = match &args.item {
        Some(item) => one(client, item).await?,
        None => crate::hearing::shown(client, args.output.trim()).await?,
    };
    client.library.set_fit(&[&uid], args.word()).await?;
    Ok(())
}
