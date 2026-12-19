//! Resolve the firmware console before retiring UEFI's stdout protocol.
#[cfg(not(test))]
use uefi::table::cfg::ConfigTableEntry;

#[cfg(not(test))]
pub fn console_address() -> Option<usize> {
    uefi::system::with_config_table(|entries| {
        let root = entries
            .iter()
            .find(|entry| entry.guid == ConfigTableEntry::ACPI2_GUID)?;
        // The firmware owns the RSDP and its referenced physical tables until handoff.
        if root.address.is_null() {
            return None;
        }
        let rsdp = unsafe { core::slice::from_raw_parts(root.address.cast::<u8>(), 36) };
        if !rsdp.starts_with(b"RSD PTR ") || rsdp[15] < 2 || !valid_checksum(rsdp) {
            return None;
        }
        let xsdt = unsafe { table(address(rsdp, 24)?, b"XSDT")? };
        let mut dsdt = None;
        for entry in xsdt[36..].chunks_exact(8) {
            let base = address(entry, 0)?;
            if let Some(spcr) = unsafe { table(base, b"SPCR") } {
                return pl011(spcr);
            }
            if &rsdp[9..15] == b"ORCLVB"
                && let Some(fadt) = unsafe { table(base, b"FACP") }
            {
                dsdt = address(fadt, 140); // X_DSDT
            }
        }
        virtualbox_uart(unsafe { table(dsdt?, b"DSDT")? })
    })
}

fn address(bytes: &[u8], offset: usize) -> Option<usize> {
    let value = u64::from_le_bytes(bytes.get(offset..offset + 8)?.try_into().ok()?);
    (value != 0).then_some(value as usize)
}

fn valid_checksum(bytes: &[u8]) -> bool {
    bytes.iter().fold(0u8, |sum, byte| sum.wrapping_add(*byte)) == 0
}

#[cfg(not(test))]
unsafe fn table<'a>(base: usize, signature: &[u8; 4]) -> Option<&'a [u8]> {
    base.checked_add(8)?;
    let header = unsafe { core::slice::from_raw_parts(base as *const u8, 8) };
    if !header.starts_with(signature) {
        return None;
    }
    let size = u32::from_le_bytes(header[4..].try_into().ok()?) as usize;
    if !(36..=1024 * 1024).contains(&size) {
        return None;
    }
    base.checked_add(size)?;
    let bytes = unsafe { core::slice::from_raw_parts(base as *const u8, size) };
    valid_checksum(bytes).then_some(bytes)
}

fn pl011(spcr: &[u8]) -> Option<usize> {
    // PL011 or SBSA UART with a system-memory Generic Address Structure.
    if !matches!(*spcr.get(36)?, 3 | 13 | 14) || *spcr.get(40)? != 0 {
        return None;
    }
    address(spcr, 44).filter(|base| base.is_multiple_of(4) && base.checked_add(0x18).is_some())
}

#[cfg(test)]
#[test]
fn validates_checksum_and_uart_description() {
    let mut table = [0u8; 80];
    table[36] = 3;
    table[44..52].copy_from_slice(&0x0900_0000u64.to_le_bytes());
    table[9] = 0u8.wrapping_sub(3 + 9);
    assert!(valid_checksum(&table));
    assert_eq!(pl011(&table), Some(0x0900_0000));
    assert_eq!(pl011(&table[..51]), None);
    table[40] = 1;
    assert!(!valid_checksum(&table));
    assert_eq!(pl011(&table), None);
    table[40] = 0;
    table[36] = 0;
    assert_eq!(pl011(&table), None);
    table[36] = 3;
    table[44] = 1;
    assert_eq!(pl011(&table), None);
}

// VirtualBox 7.2 omits SPCR. Accept just its static SRL0 device with an
// ARMH0011 HID, UID zero and a Memory32Fixed resource in the _CRS buffer.
fn virtualbox_uart(dsdt: &[u8]) -> Option<usize> {
    const SRL0: &[u8] =
        b"\x5b\x82\x3aSRL0\x08_HID\x0dARMH0011\0\x08_UID\0\x08_CRS\x11\x1a\x0a\x17\x86\x09\0\x01";
    let device = dsdt.get(36..)?.windows(60).find(|d| d.starts_with(SRL0))?;
    let resource = &device[SRL0.len()..];
    let base = u32::from_le_bytes(resource[..4].try_into().ok()?) as usize;
    let length = u32::from_le_bytes(resource[4..8].try_into().ok()?);
    (base != 0 && base.is_multiple_of(4096) && length == 4096 && device.ends_with(&[0x79, 0]))
        .then_some(base)
}

#[cfg(test)]
#[test]
fn virtualbox_reads_the_device_resource_only_for_the_known_uart() {
    let mut dsdt = vec![0; 36];
    dsdt.extend_from_slice(
        b"\x5b\x82\x3aSRL0\x08_HID\x0dARMH0011\0\x08_UID\0\x08_CRS\x11\x1a\x0a\x17",
    );
    dsdt.extend_from_slice(&[
        0x86, 9, 0, 1, 0, 0xe0, 0xdd, 0xff, 0, 0x10, 0, 0, 0x89, 6, 0, 1, 1, 32, 0, 0, 0, 0x79, 0,
    ]);
    assert_eq!(virtualbox_uart(&dsdt), Some(0xffdd_e000));
    dsdt[36 + 42] = 0xf0;
    assert_eq!(virtualbox_uart(&dsdt), Some(0xffdd_f000));
    assert_eq!(virtualbox_uart(&dsdt[..dsdt.len() - 1]), None);
    dsdt[36 + 13] = 0;
    assert_eq!(virtualbox_uart(&dsdt), None);
}
