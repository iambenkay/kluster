//! Read the loaded PE section permissions while the firmware mapping is live.
use crate::memory::{ImageLayout, Region};

fn word(bytes: &[u8], offset: usize) -> Option<u32> {
    Some(u32::from_le_bytes(
        bytes.get(offset..offset + 4)?.try_into().ok()?,
    ))
}

pub fn layout(image: Region, header: &[u8]) -> Option<ImageLayout> {
    let pe = header.get(word(header, 0x3c)? as usize..)?;
    if !pe.starts_with(b"PE\0\0") {
        return None;
    }
    let count = u16::from_le_bytes(pe.get(6..8)?.try_into().ok()?) as usize;
    let optional = u16::from_le_bytes(pe.get(20..22)?.try_into().ok()?) as usize;
    let offset = 24 + optional;
    let sections = pe.get(offset..offset + count * 40)?;
    let (mut code, mut data) = (None, None);
    for section in sections.chunks_exact(40) {
        let flags = word(section, 36)?;
        let start = image.start.checked_add(word(section, 12)?.into())?;
        let end = start.checked_add(word(section, 8)?.into())?;
        match flags & 0xa000_0000 {
            0x2000_0000 if code.is_none() => code = Some(start..end),
            0x8000_0000 if data.is_none() => data = Some(start..end),
            0 => (),
            _ => return None,
        }
    }
    ImageLayout::new(image, code?, data?).ok()
}
