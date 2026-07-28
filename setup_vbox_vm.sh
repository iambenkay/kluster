#!/usr/bin/env bash
# Create the "kluster" VirtualBox VM from scratch and attach the FAT/EFI
# disk image built by create_vbox_disk.sh. Safe to re-run: an existing VM
# with the same name is torn down first.
#
# Requires: create_vbox_disk.sh has already produced target/vbox_uefi_disk.vdi
# (run `cargo make vbox-disk` first, or this script does it for you below).

set -euo pipefail

VM_NAME="kluster"
VDI="$(pwd)/target/vbox_uefi_disk.vdi"

if VBoxManage list vms | grep -q "\"$VM_NAME\""; then
    echo "Removing existing VM '$VM_NAME'..."
    VBoxManage unregistervm "$VM_NAME" --delete
fi

bash create_vbox_disk.sh

VBoxManage createvm --name="$VM_NAME" --platform-architecture=arm --ostype=Other_arm64 --register

VBoxManage modifyvm "$VM_NAME" \
    --chipset=armv8virtual \
    --firmware=efi64 \
    --memory=2048 \
    --cpus=1 \
    --graphicscontroller=qemuramfb \
    --uart1 0x3F8 4 \
    --uart-mode1 file /tmp/vbox_serial.log

VBoxManage storagectl "$VM_NAME" --name=SATA --add=sata --controller=IntelAhci --bootable=on
VBoxManage storageattach "$VM_NAME" --storagectl=SATA --port=0 --device=0 --type=hdd --medium="$VDI"

echo "VM '$VM_NAME' created. Start it with:"
echo "  VBoxManage startvm $VM_NAME --type=gui"
echo "Serial diagnostics will be written to /tmp/vbox_serial.log"
