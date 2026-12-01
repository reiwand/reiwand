use crate::input::{resolve, strs};
use crate::library::Lib;
use crate::told::{fill, told, tr};
use crate::usage;
use anyhow::{Result, bail};
use reiwand_client::Client;
use serde_json::Value;
use std::io::{self, BufRead, IsTerminal};

const QUERY: &str = "unread:yes local:yes";
pub const UNREAD_HELP: &str =
    "Remove every imported wallpaper this version of Reiwand cannot read, with its copy, after showing them";

pub async fn rm(client: &Client, removal: Lib) -> Result<()> {
    let Lib::Rm { items, delete_files, unread, yes } = removal else { return Ok(()) };
    let lib = &client.library;
    if !unread {
        return Ok(lib.remove(&strs(&resolve(client, &items).await?), delete_files).await?);
    }
    let mut found: Vec<(String, String)> = Vec::new();
    loop {
        let page: Value = serde_json::from_str(&lib.search(QUERY, found.len() as u32, 500).await?)?;
        let listed = page["items"].as_array().cloned().unwrap_or_default();
        let named = |item: &Value, key: &str| item[key].as_str().unwrap_or_default().to_owned();
        found.extend(listed.iter().map(|item| (named(item, "uid"), named(item, "title"))));
        if listed.is_empty() || found.len() as u64 >= page["total"].as_u64().unwrap_or_default() {
            break;
        }
    }
    if found.is_empty() {
        println!("{}", tr(told("no imported wallpaper is left that this version of Reiwand cannot read")));
        return Ok(());
    }
    let one = found.len() == 1;
    let listed = match one {
        true => tr(told("1 imported wallpaper that this version of Reiwand cannot read:")),
        false => {
            fill(told("%1 imported wallpapers that this version of Reiwand cannot read:"), &[&found.len()])
        }
    };
    eprintln!("{listed}");
    found.iter().for_each(|(_, title)| eprintln!("  {title}"));
    if !yes {
        ask(one)?;
    }
    let uids: Vec<String> = found.into_iter().map(|(uid, _)| uid).collect();
    lib.remove(&strs(&uids), true).await?;
    let removed = match one {
        true => tr(told("removed 1 from the library with its copy")),
        false => fill(told("removed %1 from the library with their copies"), &[&uids.len()]),
    };
    println!("{removed}");
    Ok(())
}

fn ask(one: bool) -> Result<()> {
    let (hint, question) = match one {
        true => (
            told("add --yes to remove it without asking"),
            told("Remove it and its copy from the library? [y/N] "),
        ),
        false => (
            told("add --yes to remove them without asking"),
            told("Remove them and their copies from the library? [y/N] "),
        ),
    };
    if !io::stdin().is_terminal() {
        return Err(usage(tr(hint)));
    }
    eprint!("{}", tr(question));
    let mut answer = String::new();
    io::stdin().lock().read_line(&mut answer)?;
    match crate::consent::agreed(&answer) {
        true => Ok(()),
        false => bail!("{}", tr(told("nothing was removed"))),
    }
}
