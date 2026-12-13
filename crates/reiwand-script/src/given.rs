use crate::wire::{Cursor, Wire};
use rquickjs::{Ctx, Object, Result};

pub type Reduced = (u8, Vec<f32>);

pub(crate) fn send(w: &mut Wire, rows: &[Reduced], sent: &mut Vec<Reduced>) {
    w.u8(rows.len() as u8);
    for (listen, row) in rows {
        w.u8(*listen).u8(row.len() as u8).f32s(row);
    }
    sent.clear();
    sent.extend_from_slice(rows);
}

pub(crate) fn apply<'js>(ctx: &Ctx<'js>, audio: &Object<'js>, c: &mut Cursor) -> Result<()> {
    let given = Object::new(ctx.clone())?;
    for _ in 0..c.u8()? {
        let (listen, count) = (c.u8()?, usize::from(c.u8()?));
        let bytes = c.take(4 * count)?.as_chunks::<4>().0;
        let row: Vec<f32> = bytes.iter().map(|b| f32::from_le_bytes(*b)).collect();
        given.set(format!("{listen}/{count}"), row)?;
    }
    audio.set("given", given)
}
