if [ ! -f "target/aarch64-unknown-uefi/edk2-aarch64-code.fd" ]; then
    echo "Aarch64 UEFI firmware is missing! Copying it from /opt/homebrew..."
    cp $(find /opt/homebrew/ -name "edk2-aarch64-code.fd" | head -n 1) target/aarch64-unknown-uefi/edk2-aarch64-code.fd
fi
