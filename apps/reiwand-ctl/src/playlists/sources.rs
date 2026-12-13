use super::PL;
use crate::cli::JSON;
use crate::input::path_arg;
use crate::show::{self, table, text};
use crate::told::{fill, told};
use anyhow::Result;
use clap::Subcommand;
use reiwand_client::Client;
use reiwand_core::model::{PlaylistPage, PlaylistSource, SourceKind};

const KIND: &str = "provider (its id), library (a search), folder (a path) or hand (items you add)";
const WEIGHT: &str = "Share of the turns, from 1 to 10";
const INDEX: &str = "Position of the source, from 0";

#[derive(Subcommand, Debug)]
pub enum Sourcing {
    #[command(about = "List the sources of a playlist, with their weight and how many items each has")]
    Ls {
        #[arg(value_name = "PL", help = PL)]
        playlist: String,
        #[arg(long, help = JSON)]
        json: bool,
    },
    #[command(about = "Add a source to a playlist and print its position")]
    Add {
        #[arg(value_name = "PL", help = PL)]
        playlist: String,
        #[arg(value_name = "KIND", help = KIND)]
        kind: String,
        #[arg(
            value_name = "VALUE",
            default_value = "",
            help = "Provider id, search or folder; nothing for hand"
        )]
        value: String,
        #[arg(long, value_name = "WEIGHT", default_value_t = 1, help = WEIGHT)]
        weight: u32,
    },
    #[command(about = "Change the value or the weight of a source; what is left out stays")]
    Set {
        #[arg(value_name = "PL", help = PL)]
        playlist: String,
        #[arg(value_name = "INDEX", help = INDEX)]
        index: u32,
        #[arg(long, value_name = "VALUE", help = "New provider id, search or folder")]
        value: Option<String>,
        #[arg(long, value_name = "WEIGHT", help = WEIGHT)]
        weight: Option<u32>,
    },
    #[command(about = "Remove a source from a playlist (it keeps at least one)")]
    Rm {
        #[arg(value_name = "PL", help = PL)]
        playlist: String,
        #[arg(value_name = "INDEX", help = INDEX)]
        index: u32,
        #[arg(long, help = "With the source chosen by hand, also forget its items and print their uids")]
        forget: bool,
    },
    #[command(about = "Move a source of a playlist to another position")]
    Move {
        #[arg(value_name = "PL", help = PL)]
        playlist: String,
        #[arg(help = "Position of the source to move, from 0")]
        from: u32,
        #[arg(help = "Position it moves to, from 0")]
        to: u32,
    },
}

pub fn sources(page: PlaylistPage) -> String {
    let rows = page.playlist.sources.into_iter().enumerate().map(|(at, s)| {
        vec![at.to_string(), text(&s.kind), s.weight.to_string(), s.count.to_string(), s.value]
    });
    table(&["#", "KIND", "WEIGHT", "COUNT", "VALUE"], rows)
}

async fn current(client: &Client, playlist: &str) -> Result<Vec<PlaylistSource>> {
    Ok(reiwand_client::parse::<PlaylistPage>(&client.playlists.get(playlist, 0, 0).await?)?.playlist.sources)
}

pub async fn hand_offset(client: &Client, playlist: &str) -> Result<u32> {
    let sources = current(client, playlist).await?;
    Ok(sources.iter().take_while(|s| s.kind != SourceKind::Hand).map(|s| s.count).sum())
}

pub async fn run(client: &Client, command: Sourcing) -> Result<()> {
    let pl = &client.playlists;
    match command {
        Sourcing::Ls { playlist, json } => show::reply(pl.get(&playlist, 0, 0).await?, json, sources)?,
        Sourcing::Add { playlist, kind, value, weight } => {
            let value = if kind == "folder" { path_arg(&value)? } else { value };
            println!("{}", pl.add_source(&playlist, &kind, &value, weight).await?)
        }
        Sourcing::Set { playlist, index, value, weight } => {
            let was = current(client, &playlist).await?;
            let old = was
                .get(index as usize)
                .ok_or_else(|| crate::usage(fill(told("the playlist has no source %1"), &[&index])))?;
            let value = match value {
                Some(v) if old.kind == SourceKind::Folder => path_arg(&v)?,
                Some(v) => v,
                None => old.value.clone(),
            };
            pl.set_source(&playlist, index, &value, weight.unwrap_or(old.weight)).await?
        }
        Sourcing::Rm { playlist, index, forget: false } => pl.remove_source(&playlist, index).await?,
        Sourcing::Rm { playlist, index, forget: true } => {
            pl.forget_source(&playlist, index).await?.iter().for_each(|uid| println!("{uid}"))
        }
        Sourcing::Move { playlist, from, to } => pl.move_source(&playlist, from, to).await?,
    }
    Ok(())
}

pub fn said(command: &Sourcing) -> Option<String> {
    Some(match command {
        Sourcing::Set { playlist, index, .. } => {
            fill(told("source %1 of playlist %2 changed"), &[index, playlist])
        }
        Sourcing::Rm { playlist, index, forget: false } => {
            fill(told("source %1 removed from playlist %2"), &[index, playlist])
        }
        Sourcing::Move { playlist, from, to } => {
            fill(told("source %1 of playlist %2 moved to %3"), &[from, playlist, to])
        }
        Sourcing::Ls { .. } | Sourcing::Add { .. } | Sourcing::Rm { forget: true, .. } => return None,
    })
}
