#!/usr/bin/env bash
# Build a raw FAT32 disk image containing \EFI\BOOT\BOOTAA64.EFI, then
# convert it to a VDI VirtualBox can attach as a virtual hard disk.

set -euo pipefail

EFI_BIN="target/aarch64-unknown-uefi/release/op_sys.efi"
IMG="target/vbox_uefi_disk.img"
VDI="target/vbox_uefi_disk.vdi"

VDI_UUID="0A90979C-C624-4191-803B-263F92EB251B"

if [[ ! -f "$EFI_BIN" ]]; then
    echo "error: $EFI_BIN not found; run 'cargo make compile-uefi' first" >&2
    exit 1
fi

rm -f "$IMG" "$VDI"

dd if=/dev/zero of="$IMG" bs=1m count=64 status=none

dev=$(hdiutil attach -imagekey diskimage-class=CRawDiskImage -nomount "$IMG" | tr -d '[:space:]')
cleanup() { hdiutil detach "$dev" >/dev/null 2>&1 || true; }
trap cleanup EXIT

newfs_msdos -F 32 -v EFI "$dev" >/dev/null

diskutil mount "$dev" >/dev/null
mount_point=$(diskutil info "$dev" | awk -F': +' '/Mount Point/ {print $2}')

mkdir -p "$mount_point/EFI/BOOT"
cp "$EFI_BIN" "$mount_point/EFI/BOOT/BOOTAA64.EFI"

diskutil unmount "$dev" >/dev/null

VBoxManage convertfromraw "$IMG" "$VDI" --format VDI
VBoxManage internalcommands sethduuid "$VDI" "$VDI_UUID"

echo "Built $VDI"
