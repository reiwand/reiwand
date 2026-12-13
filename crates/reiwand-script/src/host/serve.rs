use crate::wire::{receive, send};
use crate::{Error, Limits, Script, Setup};

pub fn serve() -> std::io::Result<()> {
    crate::sandbox()?;
    let (mut input, mut out) = (std::io::stdin().lock(), std::io::stdout().lock());
    let (mut script, mut buf): (Option<Script>, Vec<u8>) = (None, Vec::new());
    while let Some(tag) = receive(&mut input, &mut buf)? {
        let reply = match tag {
            b'L' => serde_json::from_slice::<Setup>(&buf)
                .map_err(|e| Error::Host(e.to_string()))
                .inspect(|setup| setup.wall.iter().for_each(|(_, zone)| crate::clock::set_zone(zone)))
                .and_then(|setup| Script::load(&setup, Limits::default()))
                .map(|loaded| script = Some(loaded.following_zone()))
                .map(|()| None),
            b'F' => script.as_mut().ok_or(Error::Disabled).and_then(|s| s.run(&buf)),
            _ => Err(Error::Host("an unknown message".into())),
        };
        match reply {
            Ok(None) => send(&mut out, 0, &[])?,
            Ok(Some(text)) => match script.as_ref().map(Script::blob).filter(|b| !b.is_empty()) {
                Some(blob) => {
                    let body = [&(text.len() as u32).to_le_bytes()[..], text.as_bytes(), blob].concat();
                    send(&mut out, 4, &body)?
                }
                None => send(&mut out, 1, text.as_bytes())?,
            },
            Err(e) => send(&mut out, 2, serde_json::to_string(&e)?.as_bytes())?,
        }
    }
    script.iter_mut().for_each(Script::destroy);
    Ok(())
}
