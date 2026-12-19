# kluster

Kluster is an AI-assisted project. Benjamin is the primary stakeholder and decision maker.

[Design handbook](docs/README.md) · [Implementation phases](docs/phases.md)

## Introduction

A small bare-metal AArch64 operating system, written in Rust. It boots two ways:

- **On Raspberry Pi hardware** (BCM2712/BCM2711) via the Pi's own firmware
  boot path, driving the display through the VideoCore mailbox — no
  bootloader beyond the Pi firmware, no host OS, no `std`.
- **As a generic UEFI application** (`BOOTAA64.EFI`) on anything with AArch64
  UEFI firmware — QEMU's `virt` machine, VirtualBox's ARM64 guests, and in
  principle real non-Pi hardware — driving the display through UEFI's
  Graphics Output Protocol (GOP) instead of the mailbox.

Both backends feed the same board-agnostic `FrameConfig`/`DisplayBuffer` in
`motherboards/display.rs`, so the drawing code, font, and console are written
once and shared across every target.

---

## Working today

### Boot & CPU

- **Raspberry Pi path** — custom AArch64 boot path (`_start`) linked at the
  Pi firmware's load address (`0x80000`) via a hand-written linker script.
  Boot-core selection parks the three secondary cores in `wfe` and runs the
  kernel on core 0 only. Zeroes BSS, sets up the boot stack, enters Rust.
- **UEFI path** — built for the `aarch64-unknown-uefi` target using the
  [`uefi`](https://crates.io/crates/uefi) crate's `#[entry]` macro. Firmware
  loads and relocates the PE/COFF binary itself, so there's no hand-written
  boot assembly or linker script for this variant.
- Boot reports the entry exception level, MIDR and MPIDR. Both paths enter
  EL1 on a kernel stack with interrupts masked. EL2 entry uses an exception
  return to EL1. Other entry levels halt with a diagnostic.
- The Pi installs fatal exception vectors before discovery. UEFI installs
  them immediately after a successful `ExitBootServices`. A fault switches
  to a dedicated 16 KiB stack before reporting the saved processor state.
- A Rust panic reports its source location and message to available outputs,
  then halts. The Pi 5 needs a working framebuffer for visible diagnostics.

### Physical memory discovery

Both boot paths construct [BootInfo](src/boot.rs) with the entry CPU state,
discovery source, exact kernel image bounds, optional framebuffer and a
[physical memory map](src/memory.rs). The diagnostic trace prints half-open
address ranges in ascending order. Only complete 4 KiB pages count as usable.
Reservations cover every page they touch. Adjacent ranges of the same kind
merge, and gaps remain unavailable. The early map can hold 256 ranges before
compaction. An overflow, conflict or missing kernel backing stops boot.

- **Pi firmware.** Kluster preserves the [AArch64 entry pointer](https://docs.kernel.org/arch/arm64/booting.html)
  in `x0`. The [device-tree reader](src/motherboards/raspberrypi/fdt.rs)
  accepts the [version 17 layout](https://devicetree-specification.readthedocs.io/en/stable/flattened-format.html),
  including multiple RAM banks, static reserved-memory ranges, the reservation
  block and an optional initial ramdisk. It protects the blob, low boot stack,
  kernel through BSS, known device windows and framebuffer. Without a tree,
  including QEMU's legacy tag boot, the [ARM memory mailbox query](https://github.com/raspberrypi/firmware/wiki/Mailbox-property-interface)
  describes a single bank with 32-bit base and size. It cannot enumerate
  additional banks. Malformed trees fail discovery instead of triggering this fallback.
- **UEFI.** Kluster reads the loaded image bounds and
  [PE section permissions](https://learn.microsoft.com/en-us/windows/win32/debug/pe-format#section-table-section-headers),
  releases the protocol handles and uses the final
  [memory map](https://uefi.org/htmlspecs/ACPI_Spec_6_4_html/15_System_Address_Map_Interfaces/uefi-getmemorymap-boot-services-function.html)
  returned by the boot services exit helper. Only ordinary conventional
  memory becomes available. Loader, boot services, runtime, ACPI, device
  and unrecognized ranges stay excluded. The full graphics allocation is
  reserved even if it exceeds the visible image.

### Memory ownership

The printed byte count describes usable RAM at handoff. The
[frame allocator](src/frames.rs) takes contiguous runs from the first
suitable extent and coalesces adjacent runs on release. It excludes page
zero. The free list has room for 256 extents. A release that cannot fit
returns ownership of the run to its caller.

The [shared mapping policy](src/mappings.rs) describes identity mappings.
The [AArch64 backend](src/processors/aarch64/mmu.rs) builds four levels of
translation tables using 4 KiB pages and aligned 2 MiB blocks. Only kernel
code is executable, and it is read-only. RAM uses write-back caching,
device registers use Device-nGnRE and the framebuffer is non-cacheable.
Firmware reservations, page zero and the guards below both stacks stay
unmapped. All mappings are privileged. The boot CPU uses a 128 KiB stack.

The [kernel heap](src/heap.rs) owns 64 KiB with one unmapped page on each
side. Boot checks translation permissions, heap alignment, oversized
allocation failure, deallocation and reuse of a physical frame. The CPU
parks after the boot demonstration. There is no scheduler or user space yet.

### Graphics

Two backends, each producing the same `FrameConfig` (base address, size,
width, height, stride, bytes-per-pixel, BGR/RGB order):

- **VideoCore mailbox driver** (Pi) — property-tags channel (channel 8)
  request/response with polling. HDMI framebuffer setup — physical + virtual
  size, depth, pixel order, framebuffer allocation, pitch — all read back
  from the firmware at runtime. Runtime `bpp = pitch / width` handles the Pi
  5's actual **16-bit RGB565** framebuffer and QEMU `raspi4b`'s 32-bit
  framebuffer from the same code path.
- **UEFI GOP driver** (generic) — locates the `GraphicsOutput` protocol,
  reads the current mode's resolution/stride/pixel format, and takes the
  linear framebuffer pointer directly. Only direct-write pixel formats
  (`PixelFormat::Rgb`/`Bgr`) are supported today; `Bitmask`/`BltOnly` GOP
  implementations (e.g. QEMU's `virtio-gpu-pci`) are rejected with a
  diagnostic over UEFI's stdout rather than hanging silently — see
  [Running on QEMU (UEFI)](#running-on-qemu-uefi) for why the choice of
  display device matters here.

Once either backend produces a `FrameConfig`, the shared code in
`motherboards/display.rs` takes over — it doesn't know or care which board
built the config:

- **Drawing primitives** (all `i32` coordinates with on-screen clipping;
  off-screen vertices are silently dropped): `clear(color)`, `draw_pixel`,
  `draw_rect` (auto-clipped, order-agnostic), `draw_triangle` (half-space
  rasterizer, both windings).
- **Color** — RGBA `Color` with explicit packing methods (`rgba`/`bgra` for
  32bpp, `rgb565`/`bgr565` for 16bpp). `write_color` picks the right one at
  write time from the active `FrameConfig`'s `bpp` and `bgr` fields, so the
  Pi 5's real 16-bit hardware framebuffer and every 32-bit framebuffer (QEMU,
  UEFI GOP) go through the same drawing code without either corrupting the
  other.

### Text and diagnostics

- The 8×8 font covers upper and lowercase letters, digits and basic source
  path punctuation. The framebuffer console wraps at screen edges.
- The QEMU Pi 4 build mirrors diagnostics to UART0 from early boot. UEFI
  uses firmware stdout until handoff, then the framebuffer and a PL011
  serial port when available. The [ACPI reader](src/motherboards/generic_uefi/acpi.rs)
  uses SPCR or the specific static SRL0 resource emitted by VirtualBox 7.2.
  Other AML device descriptions require additional support.
- Synchronous exceptions report the vector slot, saved program counter,
  processor status and syndrome. Aborts with a valid fault address include it.
  See the [Arm exception model](https://developer.arm.com/-/media/Arm%20Developer%20Community/PDF/Learn%20the%20Architecture/Exception%20model.pdf?revision=a62f2bf2-b08a-4a4f-8cbe-38c67ddf4434#page=16)
  for the vector layout.

### Build & run

- Cargo features select the target board (see [Feature flags](#feature-flags)).
- `cargo make` tasks:
  - `compile-raspi5` / `compile-qemu-raspi4` — objcopy the ELF into a flat
    `kernel_2712.img`.
  - `sync-raspi5` — copy the image to a mounted SD card at `/Volumes/bootfs`.
  - `qemu-raspi4` — build for QEMU's `raspi4b` machine and launch it.
  - `compile-uefi` — build the `aarch64-unknown-uefi` binary.
  - `qemu-uefi` — build the UEFI binary, package it as `BOOTAA64.EFI` on a
    FAT boot disk, and launch QEMU's `virt` machine with OVMF firmware.
  - `vbox-disk` — build the UEFI binary and produce a VirtualBox-ready VDI
    disk image (see [Running on VirtualBox](#running-on-virtualbox)).

---

## Feature flags

kluster uses Cargo features to select the target board.

| Feature        | What it selects                                                                                                                  |
| -------------- | -------------------------------------------------------------------------------------------------------------------------------- |
| `raspi`        | Base marker enabling the `motherboards::raspberrypi` module.                                                                     |
| `rpi5`         | BCM2712 addresses: mailbox at `0x10_7C01_3880`, A76 tuning. Implies `raspi` + `device`.                                          |
| `rpi4`         | BCM2711 addresses: mailbox at `0xFE00_B880`, A72 tuning. Implies `raspi`.                                                        |
| `device`       | Running on real Pi hardware (framebuffer resolution/defaults).                                                                   |
| `emulator`     | Running under QEMU `raspi4b`.                                                                                                    |
| `generic-uefi` | Build for `aarch64-unknown-uefi`; drive the display through UEFI GOP instead of the mailbox. Pulls in the `uefi` crate. Default. |

### Recommended combinations

| Where I'm running        | Cargo flags                                      |
| ------------------------ | ------------------------------------------------ |
| Raspberry Pi 5 hardware  | `--no-default-features --features rpi5`          |
| QEMU `raspi4b`           | `--no-default-features --features emulator,rpi4` |
| QEMU `virt` / VirtualBox | _(default)_ — same as `--features generic-uefi`  |

`cargo make` tasks bake the right combination in, so in day-to-day use you
don't pass features by hand.

### Adding a new target

Add a board module under `src/motherboards/` and select it in
[`motherboards/mod.rs`](src/motherboards/mod.rs). Supply the firmware
entry, diagnostics, display configuration, loaded image layout, device
reservations and final physical memory inventory. Close firmware services
before returning memory to the shared kernel.

A CPU backend under `src/processors/` owns register access, privilege
transitions, exception vectors, translation tables and idle instructions.
Keep firmware protocols and board addresses out of the CPU backend. Reuse
the shared boot, allocation and mapping tests and add boot cases for the
new hardware.

---

## In development

These are on the roadmap and in various states of design — not shipping yet.

### 🗂 FAT32 read-only filesystem

A `BlockDevice` trait with a RAM-backed impl first (embedded disk image via
`include_bytes!`), then the same trait implemented by a real SD driver. Lets
the kernel open and read files by path (`/HELLO.TXT`) and print their
contents through the console. Short 8.3 names first; LFN later.

### Recoverable exceptions

Save and restore exception frames before enabling interrupt-driven execution.

### ⏱ Timers & interrupts

Bring up the ARM generic timer and the GIC-400 on the Pi 5. Enable IRQs.
Foundation for any preemptive scheduling later.

### 🧵 Multicore

Wake secondary cores via **PSCI** (`smc #0` with `PSCI_CPU_ON`) — the method
both the Pi 5 device tree and generic UEFI/ACPI platforms specify, so this
lands once and benefits both backends. Per-core stacks and a per-core entry.

### 💾 SD host controller driver

BCM2712 SDHCI initialization sequence (`CMD0` → `ACMD41` → …), CSD/CID
parsing, high-speed switch, and DMA-based block reads. Drops into the same
`BlockDevice` trait FAT32 targets.

### 🔤 Full ASCII font

Extend the 8×8 glyph table to cover lowercase and common punctuation, so
`println!` can render real messages without the current auto-uppercase fold.

### 🖥 Host-testable rasterizer

Refactor the drawing primitives to target a `&mut [u8]` + geometry struct so
the rasterizer runs unchanged inside a `minifb` window on macOS/Linux for
tight visual iteration — no SD-card swap loop required. Also the natural
path to real `cargo test` coverage: splitting the board-agnostic logic
(`color.rs`, `geometry.rs`, the rasterizer math in `display.rs`) into a
`lib.rs` marked `#![cfg_attr(not(test), no_std)]` would let those pieces run
as ordinary host-native tests on macOS, with no QEMU or custom test runner
involved — only the boot entry and hardware-specific drivers in `main.rs`
would remain untestable this way, which is inherent to what they are.

### 🖼 Ultrawide 3440×1440 output

`config.txt` tuning (`hdmi_cvt`, `max_framebuffer_*`, `framebuffer_depth=32`)
to get the Pi 5's HDMI to actually output the panel's native resolution
instead of clamping to 1080p. Requires experimenting with BCM2712 firmware
quirks.

### 🎨 Blt-based GOP fallback

The UEFI backend currently only supports direct-write GOP framebuffers
(`PixelFormat::Rgb`/`Bgr`). Devices that report `BltOnly` (QEMU's
`virtio-gpu-pci`, notably) have no CPU-writable linear buffer at all — pixels
have to be assembled in a RAM-side backing buffer and submitted via
`GraphicsOutput::blt()` once per frame instead. Worth doing eventually since
it's the more general path (and unlocks resolutions bigger than `ramfb`'s
fixed mode list), but real UEFI firmware overwhelmingly supports direct-write
GOP already, so it isn't blocking anything today.

---

## Getting started

Prereqs (macOS):

```bash
# rustup + nightly + AArch64 targets
rustup toolchain install nightly
rustup target add aarch64-unknown-none-softfloat --toolchain nightly
rustup target add aarch64-unknown-uefi --toolchain nightly
rustup component add llvm-tools-preview --toolchain nightly
cargo install cargo-binutils cargo-make
brew install qemu dtc
```

### Core tests

Run these commands from the repository root with Python 3.11 or newer and the
build tools above. The full matrix also needs VirtualBox 7.2 with ARM64 guest
support on Apple Silicon. The VirtualBox backend uses macOS `hdiutil` and
`sips` to build a temporary boot disk and read the screenshot.

| Command | Coverage |
| --- | --- |
| `cargo make test` | Core suite with host tests, Pi 5 build and QEMU |
| `cargo make test-all` | Core suite plus VirtualBox |
| `cargo make test-host` | Rust memory, firmware and fault tests plus Python harness checks |
| `cargo make test-raspi4` | Emulated Pi 4 boot, panic, breakpoint, data abort and guard fault |
| `cargo make test-qemu` | Pi 4 and UEFI on QEMU |
| `cargo make test-vbox` | UEFI on VirtualBox |
| `cargo make test-uefi` | Shared UEFI tests on both backends |

[GitHub Actions](.github/workflows/test.yml) runs the same core suite as
`cargo make test` on pushes to `main` and pull requests targeting `main`.
It uses a Linux runner with Debian Trixie, QEMU and EDK2. VirtualBox runs
locally on Apple Silicon with `cargo make test-vbox` or `cargo make test-all`.

The Pi 5 check only compiles the image. The Pi 4 cases exercise both the
mailbox fallback and an explicit [device-tree fixture](tests/fixtures/raspi4.dts)
compiled by `dtc`. Host tests include malformed metadata, banks above 4 GiB,
reservation splitting, address overflow and map capacity. Both UEFI backends
test 512 MiB and 1 GiB of RAM. The tests independently sum usable regions
and verify alignment, ordering, image and framebuffer coverage. They
check that the translation root, guarded heap and recycled frame are
disjoint and backed by usable RAM. A deliberate read past the heap must
produce an EL1 translation fault at the exact guard address on both boot paths.
Injecting a reservation over the image must stop boot before allocation.

Both UEFI backends boot the same
AArch64 executable with and without a display. With graphics enabled, the
harness checks the serial boot record, framebuffer dimensions and samples
the colors of three shapes and the console. Without graphics, it checks the
fallback diagnostics through boot completion.

**VirtualBox reuse.** The harness creates one dedicated `kluster-test` VM
and reuses its registered identity on subsequent runs. Each case cold-boots
with a fresh temporary VDI and serial log. On exit it powers off the guest,
detaches the disk and disconnects the log. The registration and firmware
state persist. The separate interactive `kluster` VM is never used.

Leave `kluster-test` powered off with its SATA port empty. The harness refuses
a busy VM, an occupied boot port or a VM without its ownership marker.
A per-user lock prevents concurrent test runs from reconfiguring the same VM.
The manual setup script below is unnecessary for automated tests.

QEMU launches a fresh process for each case. The harness searches the UEFI
build directory and QEMU data directories for `edk2-aarch64-code.fd`. Set
`KLUSTER_UEFI_FIRMWARE` to select a specific file. Run individual cases with
`python3 -B tests/run.py CoreTests.test_breakpoint`. The `smoke-panic`,
`smoke-exception`, `smoke-invalid-map`, `smoke-guard` and `smoke-abort` features deliberately halt the emulated
guest. Use them only through the test harness.

### Running on QEMU (Raspberry Pi emulation)

```bash
cargo make qemu-raspi4
```

### Running on QEMU (UEFI)

```bash
cargo make qemu-uefi
```

This builds the `aarch64-unknown-uefi` binary, copies it to
`target/uefi_disk/EFI/BOOT/bootaa64.efi`, and boots QEMU's `virt` machine
with OVMF firmware plus a `ramfb` display device. **`ramfb` matters here** —
it's what gives UEFI a genuine direct-write linear framebuffer. QEMU's other
common display option, `virtio-gpu-pci`, reports a `BltOnly` pixel format
instead, which this kernel doesn't support yet (see
[🎨 Blt-based GOP fallback](#-blt-based-gop-fallback)) — swapping devices in
`Makefile.toml` will silently regress this to a blank screen.

### Running on VirtualBox

Requires VirtualBox 7.x with ARM64 guest support (Apple Silicon hosts).

```bash
bash setup_vbox_vm.sh
```

This tears down any existing `kluster` VM, builds the UEFI binary and a FAT
boot disk (`create_vbox_disk.sh` — a real disk image file, since VirtualBox
can't synthesize a FAT filesystem from a host directory the way QEMU's
`fat:` driver can), creates an ARM64 VM (`--chipset=armv8virtual
--firmware=efi64`), and attaches the disk. VirtualBox's default `vboxvga`
graphics controller crashes outright on the ARM chipset
(`VERR_PGM_RAM_CONFLICT`) — the script sets `--graphicscontroller=qemuramfb`,
VirtualBox's own direct-write framebuffer device and the ARM-side analogue of
QEMU's `ramfb`.

```bash
VBoxManage startvm kluster --type=gui
```

Serial diagnostics (GOP handle/pixel-format failures, resolution/stride once
it succeeds) are written to `/tmp/vbox_serial.log`.

**Updating after a code change** — the VM itself doesn't need to be
recreated, only the disk image:

```bash
VBoxManage controlvm kluster poweroff   # only if currently running
cargo make vbox-disk
VBoxManage startvm kluster --type=gui
```

`create_vbox_disk.sh` stamps the rebuilt VDI with a fixed UUID
(`sethduuid`), so VirtualBox's media registry never drifts out of sync
between rebuilds and the VM doesn't need to be recreated.

### Flash and run on a Pi 5

SD card mounted at `/Volumes/bootfs`:

```bash
cargo make sync-raspi5
```

---

## Project structure

```
src/
├── main.rs              // crate root, module declarations
├── kernel.rs             // kernel::main — the platform-agnostic entry
├── boot.rs               // normalized boot description
├── memory.rs             // physical ranges, reservations and validation
├── frames.rs             // physical frame allocation and release
├── mappings.rs           // permissions and guard pages
├── heap.rs               // guarded kernel heap
├── color.rs               // Color: RGBA storage + component access
├── geometry.rs            // Point + basic geometry types
├── panic_cfg.rs           // #[panic_handler] + eh_personality
├── print.rs               // print! / println! macros
├── types.rs               // shared type aliases (KernelError/KernelResult)
├── processors/
│   └── aarch64/           // AArch64 entry, exception vectors, EL1 and MMU
└── motherboards/
    ├── display.rs          // FrameConfig + DisplayBuffer — shared drawing, font; board-agnostic
    ├── console.rs          // GenericWriter — framebuffer-backed println! console, shared
    ├── raspberrypi/        // Pi-specific: mailbox, HDMI mode setup, kernel.ld linker script
    └── generic_uefi/       // UEFI entry, GOP, ACPI, PE image and firmware handoff
```

`kernel.rs` coordinates CPU discovery, diagnostics and display startup.
Board modules supply frame configuration and platform output. Drawing and
text rendering are shared. The AArch64 module owns processor state and
exception entry. See [the test harness](tests/run.py) for reproducible boot
and fault checks.
