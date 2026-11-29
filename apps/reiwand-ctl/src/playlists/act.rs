use super::{Playlist, history, playlists, rules};
use crate::input::{path_arg, resolve, strs};
use crate::show;
use crate::told::{fill, told, tr};
use crate::usage;
use anyhow::Result;
use reiwand_client::{Client, parse};
use reiwand_core::model::PlaylistPage;
use std::collections::{BTreeMap, BTreeSet};

pub async fn run(client: &Client, command: Playlist) -> Result<()> {
    let pl = &client.playlists;
    match command {
        Playlist::Ls { json } => show::reply(pl.list().await?, json, playlists)?,
        Playlist::Show { playlist, page, json } => {
            show::reply(pl.get(&playlist, page.offset, page.limit).await?, json, super::page)?
        }
        Playlist::New { name, query } => println!("{}", pl.create(&name, &query).await?),
        Playlist::Rename { playlist, name } => pl.rename(&playlist, &name).await?,
        Playlist::Query { playlist, query } => pl.set_query(&playlist, &query).await?,
        Playlist::Rm { playlist } => pl.delete(&playlist).await?,
        Playlist::Add { playlist, items, folder, follow } => {
            if !items.is_empty() {
                pl.add_items(&playlist, &strs(&resolve(client, &items).await?)).await?
            }
            if let Some(folder) = folder {
                let count = pl.add_folder(&playlist, &path_arg(&folder)?, follow).await?;
                eprintln!("{}", fill(told("The folder has %1 pictures and videos"), &[&count]));
            }
        }
        Playlist::Rotate { items, folder, follow, every, name, out } => {
            let uids = resolve(client, &items).await?;
            let folder = folder.map(|f| path_arg(&f)).transpose()?.unwrap_or_default();
            let name = name.unwrap_or_else(|| {
                if folder.is_empty() { tr(told("Wallpaper rotation")) } else { String::new() }
            });
            let at = crate::inputs::asking(client, &out.output, async {
                let uid = pl.rotate(&name, &strs(&uids), &folder, follow, &every, &out.output).await?;
                println!("{uid}");
                Ok(())
            });
            at.await?
        }
        Playlist::Remove { playlist, items } => {
            pl.remove_items(&playlist, &strs(&resolve(client, &items).await?)).await?
        }
        Playlist::RemoveAt { playlist, indexes } => {
            let (mut uids, first) = (BTreeMap::new(), super::sources::hand_offset(client, &playlist).await?);
            for &index in indexes.iter().collect::<BTreeSet<_>>() {
                if !uids.contains_key(&index) {
                    let page: PlaylistPage = parse(&pl.get(&playlist, first + index, 500).await?)?;
                    uids.extend((index..).zip(page.items.into_iter().map(|item| item.uid)));
                }
            }
            let at = |i: &u32| uids.get(i).map(String::as_str);
            let expected = indexes
                .iter()
                .map(|i| at(i).ok_or_else(|| usage(fill(told("the playlist has no entry %1"), &[&i]))));
            pl.remove_entries(&playlist, &indexes, &expected.collect::<Result<Vec<_>>>()?).await?
        }
        Playlist::InsertAt { playlist, index, items } => {
            let uids = resolve(client, &items).await?;
            let indexes: Vec<u32> = (index..).take(uids.len()).collect();
            pl.insert_entries(&playlist, &indexes, &strs(&uids)).await?
        }
        Playlist::Clear { playlist } => {
            pl.clear_entries(&playlist).await?.iter().for_each(|uid| println!("{uid}"))
        }
        Playlist::Move { playlist, from, to } => {
            let first = super::sources::hand_offset(client, &playlist).await?;
            let page: PlaylistPage = parse(&pl.get(&playlist, first + from, 1).await?)?;
            let expected = page
                .items
                .first()
                .ok_or_else(|| usage(fill(told("the playlist has no entry %1"), &[&from])))?;
            pl.move_item(&playlist, from, to, &expected.uid).await?
        }
        Playlist::Rule { playlist, key: Some(key), value: Some(value), .. } => {
            pl.set_rule(&playlist, &key, &value).await?
        }
        Playlist::Rule { playlist, key, json, .. } => {
            let reply = pl.get(&playlist, 0, 0).await?;
            let text = match json {
                true => show::raw(&reply)?,
                false => show::pick(rules(&parse::<PlaylistPage>(&reply)?.playlist.rules), key.as_deref())?,
            };
            print!("{text}")
        }
        Playlist::Source(command) => super::sources::run(client, command).await?,
        Playlist::Start { playlist, out } => {
            crate::inputs::asking(client, &out.output, pl.start(&playlist, &out.output)).await?
        }
        Playlist::Stop(out) => pl.stop(&out.output).await?,
        Playlist::History { output, limit, json } => {
            show::reply(pl.history(&output, limit).await?, json, history)?
        }
    }
    Ok(())
}
