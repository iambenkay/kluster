//! Read static RAM banks and reservations from the firmware's flattened device tree.
use crate::memory::{Kind, MemoryError, MemoryMap, Region};
use MemoryError::InvalidTree;

type Result<T> = core::result::Result<T, MemoryError>;

fn take<'a>(input: &mut &'a [u8], n: usize) -> Result<&'a [u8]> {
    let (value, rest) = input.split_at_checked(n).ok_or(InvalidTree)?;
    *input = rest;
    Ok(value)
}

fn word(input: &mut &[u8]) -> Result<u32> {
    Ok(u32::from_be_bytes(take(input, 4)?.try_into().unwrap()))
}

fn cells(input: &mut &[u8], count: u32) -> Result<u64> {
    match count {
        1 => Ok(word(input)? as u64),
        2 => Ok(u64::from_be_bytes(take(input, 8)?.try_into().unwrap())),
        _ => Err(InvalidTree),
    }
}

fn name(input: &[u8]) -> Result<&[u8]> {
    let len = input.iter().position(|&b| b == 0).ok_or(InvalidTree)?;
    Ok(&input[..len])
}

pub fn size(mut header: &[u8]) -> Result<usize> {
    if word(&mut header)? != 0xd00d_feed {
        return Err(InvalidTree);
    }
    let bytes = word(&mut header)? as usize;
    if !(40..=2 * 1024 * 1024).contains(&bytes) {
        return Err(InvalidTree);
    }
    Ok(bytes)
}

pub fn populate(blob: &[u8], map: &mut MemoryMap) -> Result<()> {
    let blob = blob.get(..size(blob)?).ok_or(InvalidTree)?;
    let mut header = &blob[8..40];
    let structure = word(&mut header)? as usize;
    let strings = word(&mut header)? as usize;
    let reservations = word(&mut header)? as usize;
    let version = word(&mut header)?;
    let compatible = word(&mut header)?;
    let _boot_cpu = word(&mut header)?;
    let names_size = word(&mut header)? as usize;
    let structure_size = word(&mut header)? as usize;
    if version < 17
        || compatible > 17
        || reservations < 40
        || !reservations.is_multiple_of(8)
        || !structure.is_multiple_of(4)
        || structure + structure_size > strings
    {
        return Err(InvalidTree);
    }
    let nodes = blob
        .get(structure..structure + structure_size)
        .ok_or(InvalidTree)?;
    let names = blob.get(strings..strings + names_size).ok_or(InvalidTree)?;
    // Node order is arbitrary. Collect all banks before carving out any reservations.
    scan(nodes, names, map, Kind::Usable)?;
    scan(nodes, names, map, Kind::Reserved)?;
    let mut entries = blob.get(reservations..structure).ok_or(InvalidTree)?;
    loop {
        let address = cells(&mut entries, 2)?;
        let bytes = cells(&mut entries, 2)?;
        if address == 0 && bytes == 0 {
            return Ok(());
        }
        map.reserve(Region::new(address, bytes, Kind::Reserved)?)?;
    }
}

#[derive(Clone, Copy)]
struct Layout {
    address: u32,
    size: u32,
}

impl Layout {
    fn apply(self, mut data: &[u8], map: &mut MemoryMap, kind: Kind) -> Result<()> {
        if data.is_empty() {
            return Err(InvalidTree);
        }
        while !data.is_empty() {
            let start = cells(&mut data, self.address)?;
            let bytes = cells(&mut data, self.size)?;
            if kind == Kind::Usable {
                map.add_ram(start, bytes)?;
            } else {
                map.reserve(Region::new(start, bytes, kind)?)?;
            }
        }
        Ok(())
    }

    fn property(&mut self, key: &[u8], mut value: &[u8]) -> Result<()> {
        match key {
            b"#address-cells" => self.address = word(&mut value)?,
            b"#size-cells" => self.size = word(&mut value)?,
            _ => return Ok(()),
        }
        if !value.is_empty() || !(1..=2).contains(&self.address) || !(1..=2).contains(&self.size) {
            return Err(InvalidTree);
        }
        Ok(())
    }
}

#[derive(Default)]
struct InitialRamdisk {
    start: Option<u64>,
    end: Option<u64>,
}

impl InitialRamdisk {
    fn property(&mut self, key: &[u8], mut data: &[u8]) -> Result<()> {
        let field = match key {
            b"linux,initrd-start" => &mut self.start,
            b"linux,initrd-end" => &mut self.end,
            _ => return Ok(()),
        };
        let width = match data.len() {
            4 => 1,
            8 => 2,
            _ => return Err(InvalidTree),
        };
        *field = Some(cells(&mut data, width)?);
        Ok(())
    }

    fn reserve(self, map: &mut MemoryMap) -> Result<()> {
        match (self.start, self.end) {
            (None, None) => Ok(()),
            (Some(start), Some(end)) if start < end => {
                map.reserve(Region::new(start, end - start, Kind::Reserved)?)
            }
            _ => Err(InvalidTree),
        }
    }
}

fn scan(mut nodes: &[u8], names: &[u8], map: &mut MemoryMap, kind: Kind) -> Result<()> {
    const BEGIN_NODE: u32 = 1;
    const END_NODE: u32 = 2;
    const PROPERTY: u32 = 3;
    const NOP: u32 = 4;
    const END: u32 = 9;

    let mut initrd = InitialRamdisk::default();
    let mut root = Layout {
        address: 2,
        size: 1,
    };
    let mut reserved = root;
    let mut branch = &[][..];
    let mut depth = 0usize;
    let mut registers = None;
    let mut enabled = true;

    loop {
        match word(&mut nodes)? {
            BEGIN_NODE => {
                let node = name(nodes)?;
                take(&mut nodes, (node.len() + 1).next_multiple_of(4))?;
                depth += 1;
                if depth == 2 {
                    branch = node.split(|&c| c == b'@').next().ok_or(InvalidTree)?;
                    reserved = root;
                }
                if depth == 2 || (depth == 3 && branch == b"reserved-memory") {
                    registers = None;
                    enabled = true;
                }
            }
            END_NODE => {
                if depth == 2 && branch == b"memory" && kind == Kind::Usable && enabled {
                    root.apply(registers.ok_or(InvalidTree)?, map, kind)?;
                }
                if depth == 3
                    && branch == b"reserved-memory"
                    && kind == Kind::Reserved
                    && enabled
                    && let Some(data) = registers
                {
                    reserved.apply(data, map, kind)?;
                }
                depth = depth.checked_sub(1).ok_or(InvalidTree)?;
            }
            PROPERTY if depth > 0 => {
                let len = word(&mut nodes)? as usize;
                let offset = word(&mut nodes)? as usize;
                let key = name(names.get(offset..).ok_or(InvalidTree)?)?;
                let data = &take(&mut nodes, len.next_multiple_of(4))?[..len];
                match (depth, branch) {
                    (1, _) => root.property(key, data)?,
                    (2, b"chosen") if kind == Kind::Reserved => initrd.property(key, data)?,
                    (2, b"reserved-memory") if key == b"ranges" && !data.is_empty() => {
                        return Err(InvalidTree);
                    }
                    (2, b"reserved-memory") => reserved.property(key, data)?,
                    (2, b"memory") | (3, b"reserved-memory") => match key {
                        b"reg" => registers = Some(data),
                        b"status" => enabled = matches!(name(data)?, b"okay" | b"ok"),
                        _ => {}
                    },
                    _ => {}
                }
            }
            NOP => continue,
            END if depth == 0 => return initrd.reserve(map),
            _ => return Err(InvalidTree),
        }
    }
}
