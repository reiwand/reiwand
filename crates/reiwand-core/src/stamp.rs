const MARK: &[u8] = b"reiwand-version-stamp:";
const SIZE: usize = 128;

#[used]
static SLOT: [u8; SIZE] = {
    let mut slot = [0u8; SIZE];
    let mut i = 0;
    while i < MARK.len() {
        slot[i] = MARK[i];
        i += 1;
    }
    slot
};

pub fn stamped() -> Option<&'static str> {
    let slot = unsafe { std::ptr::read_volatile(&raw const SLOT) };
    let text = &slot[MARK.len()..];
    let end = text.iter().position(|b| *b == 0).unwrap_or(text.len());
    let version = std::str::from_utf8(&text[..end]).ok().filter(|v| !v.is_empty())?;
    Some(Box::leak(version.into()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn an_unstamped_program_has_no_stamp() {
        assert_eq!(super::stamped(), None);
    }
}
