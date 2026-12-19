"""Run host tests and headless AArch64 boot tests with isolated disk images."""

import os
from pathlib import Path
import re
import shutil
import subprocess
import tempfile
import tomllib
import unittest

from test_vm import HarnessTests
from vm import Qemu, VirtualBox, boot


ROOT = Path(__file__).resolve().parents[1]
QEMU = "qemu-system-aarch64"
TARGET = "aarch64-unknown-none-softfloat"
UEFI = "aarch64-unknown-uefi"
BUILD_DIR = ROOT / os.environ.get("CARGO_TARGET_DIR", "target")
FLAGS = tomllib.loads((ROOT / "Makefile.toml").read_text())["env"]


def run(*args, **options):
    subprocess.run(args, cwd=ROOT, check=True, **options)


def build_pi(directory, features="emulator,rpi4", flags="RUSTFLAGS_PI4"):
    image = directory / "kernel.img"
    run("cargo", "build", "--locked", "--release", "--target", TARGET,
        "--no-default-features", "--features", features,
        env={**os.environ, "RUSTFLAGS": FLAGS[flags]})
    libdir = subprocess.check_output(["rustc", "--print", "target-libdir"],
                                     cwd=ROOT, text=True).strip()
    objcopy = Path(libdir).parent / "bin/llvm-objcopy"
    run(objcopy, "--strip-all", "-O", "binary", BUILD_DIR / TARGET / "release/op_sys", image)
    return image


def firmware():
    if "KLUSTER_UEFI_FIRMWARE" in os.environ:
        return Path(os.environ["KLUSTER_UEFI_FIRMWARE"]).resolve(strict=True)
    search = subprocess.check_output([QEMU, "-L", "help"], text=True)
    for directory in [ROOT / "target" / UEFI, *map(Path, search.splitlines())]:
        path = directory / "edk2-aarch64-code.fd"
        if path.is_file():
            return path.resolve()
    raise FileNotFoundError("Set KLUSTER_UEFI_FIRMWARE to the AArch64 EDK2 firmware")


class IsolatedTest(unittest.TestCase):
    def setUp(self):
        temporary = tempfile.TemporaryDirectory()
        self.addCleanup(temporary.cleanup)
        self.directory = Path(temporary.name).resolve()


class HostTests(IsolatedTest):
    def test_host(self):
        binary = self.directory / "host"
        run("rustc", "--edition=2024", "--test", "tests/host.rs", "-o", binary)
        run(binary)


class BuildTests(IsolatedTest):
    def test_pi5_build(self):
        image = build_pi(self.directory, "rpi5", "RUSTFLAGS_PI5")
        self.assertGreater(image.stat().st_size, 0)


class MemoryChecks:
    def check_memory(self, log, source):
        summary = re.search(r"Boot memory: (\w+) (\d+) regions (\d+) usable bytes", log)
        self.assertIsNotNone(summary, log)
        self.assertEqual(summary[1], source)
        ranges = [(kind, int(start, 16), int(end, 16))
                  for kind, start, end in re.findall(
                      r"Range (\w+) (0x[0-9a-f]+)\.\.(0x[0-9a-f]+)", log)]
        self.assertEqual(len(ranges), int(summary[2]), log)
        usable = 0
        previous_kind, previous_end = None, 0
        for kind, start, end in ranges:
            self.assertIn(kind, {"Usable", "Reserved", "Device", "Kernel", "Framebuffer",
                                 "BootStack", "DeviceTree", "BootServices", "Runtime", "Loader", "Acpi"})
            self.assertLess(start, end)
            self.assertGreaterEqual(start, previous_end)
            self.assertNotEqual((previous_kind, previous_end), (kind, start))
            self.assertEqual(start % 4096, 0)
            self.assertEqual(end % 4096, 0)
            if kind == "Usable":
                usable += end - start
            previous_kind, previous_end = kind, end
        self.assertGreater(usable, 0)
        self.assertEqual(usable, int(summary[3]))
        image = re.search(r"Kernel image: (0x[0-9a-f]+)\.\.(0x[0-9a-f]+)", log)
        self.assertIsNotNone(image)
        self.assertIn(("Kernel", int(image[1], 16) & ~4095,
                       (int(image[2], 16) + 4095) & ~4095), ranges)
        self.check_allocations(log, ranges)
        return ranges

    def check_allocations(self, log, ranges):
        self.assertIn("CPU EL1 MIDR:", log)
        self.assertIn("Boot vectors installed", log)
        mmu = re.search(r"MMU active: root=(0x[0-9a-f]+) code read-only, stack and heap guards verified", log)
        heap = re.search(r"Heap ready: (0x[0-9a-f]+)\.\.(0x[0-9a-f]+)", log)
        frame = re.search(r"Frame recycled: (0x[0-9a-f]+)", log)
        self.assertTrue(mmu and heap and frame, log)
        low, high = int(heap[1], 16), int(heap[2], 16)
        self.assertEqual(high - low, 16 * 4096)
        root, recycled = int(mmu[1], 16), int(frame[1], 16)
        allocations = sorted([(low - 4096, high + 4096), (root, root + 4096),
                              (recycled, recycled + 4096)])
        previous = 4096
        for start, end in allocations:
            self.assertGreaterEqual(start, previous)
            self.assertEqual(start % 4096, 0)
            self.assertTrue(any(kind == "Usable" and a <= start and end <= b
                                for kind, a, b in ranges))
            previous = end

    def check_guard_fault(self, log):
        self.assertIn("Exception: synchronous EL1 slot 4", log)
        self.assertIn("data abort", log)
        end = int(re.search(r"Heap ready: 0x[0-9a-f]+\.\.(0x[0-9a-f]+)", log)[1], 16)
        self.assertIn(f"Guard probe: {end:#018x}", log)
        self.assertIn(f"FAR: {end:#018x}", log)
        syndrome = int(re.search(r"ESR: (0x[0-9a-f]+) data abort", log)[1], 16)
        self.assertIn(syndrome & 63, range(4, 8))  # Translation fault
        self.assertNotRegex(log, "Boot complete|Panic")


class CoreTests(MemoryChecks, IsolatedTest):
    def boot_pi(self, features, marker):
        image = build_pi(self.directory, features)
        vm = Qemu(self.directory, ["-machine", "raspi4b", "-kernel", image])
        log = boot(vm, marker)
        self.assertIn("Kluster boot EL2", log)
        return log

    def test_pi_boot(self):
        log = self.boot_pi("emulator,rpi4", "Boot complete")
        self.assertRegex(log, r"CPU EL1 MIDR: 0x[0-9a-f]+ MPIDR: 0x[0-9a-f]+")
        self.assertIn("Boot vectors installed", log)
        self.assertIn("Width: 1500", log)
        self.assertNotRegex(log, "Panic|Exception:")

        ranges = self.check_memory(log, "Mailbox")
        self.assertIn(("BootStack", 0, 0x80000), ranges)
        self.assertIn(("Device", 0xfe000000, 0x100000000), ranges)
        self.assertTrue(any(kind == "Framebuffer" for kind, _, _ in ranges))

    def test_pi_device_tree(self):
        tree = self.directory / "board.dtb"
        run("dtc", "-I", "dts", "-O", "dtb", "-o", tree, "tests/fixtures/raspi4.dts")
        image = build_pi(self.directory)
        vm = Qemu(self.directory, ["-machine", "raspi4b", "-kernel", image, "-dtb", tree])
        log = boot(vm, "Boot complete")
        ranges = self.check_memory(log, "DeviceTree")
        self.assertIn(("Reserved", 0x1000000, 0x1002000), ranges)
        self.assertIn(("Reserved", 0x1100000, 0x1101000), ranges)
        self.assertIn(("Reserved", 0x1200000, 0x1201000), ranges)
        tree_info = re.search(r"Device tree: (0x[0-9a-f]+) (\d+) bytes", log)
        self.assertIsNotNone(tree_info)
        base, size = int(tree_info[1], 16), int(tree_info[2])
        self.assertIn(("DeviceTree", base & ~4095, (base + size + 4095) & ~4095), ranges)

    def test_panic_before_display(self):
        log = self.boot_pi("smoke-panic", "Panic: diagnostic test")
        self.assertRegex(log, r"Panic at src/kernel\.rs:\d+:\d+")
        self.assertNotRegex(log, "Width:|Boot complete|Exception:")

    def test_pi_rejects_reserved_image(self):
        log = self.boot_pi("emulator,rpi4,smoke-invalid-map",
                           "Panic: Boot memory discovery failed: Overlap")
        self.assertNotRegex(log, "MMU active|Heap ready|Boot complete")

    def test_pi_heap_guard(self):
        log = self.boot_pi("emulator,rpi4,smoke-guard", "FAR: 0x")
        self.check_memory(log, "Mailbox")
        self.check_guard_fault(log)

    def test_breakpoint(self):
        log = self.boot_pi("smoke-exception", "breakpoint")
        self.assertIn("Exception: synchronous EL1 slot 4", log)
        self.assertIn("ESR: 0x00000000f2000042 breakpoint", log)
        self.assertNotRegex(log, "FAR:|Boot complete|Panic")
        address = int(re.search(r"ELR: (0x[0-9a-f]+) SPSR:", log)[1], 16)
        offset = address - 0x80000
        self.assertGreaterEqual(offset, 0)
        image = (self.directory / "kernel.img").read_bytes()
        self.assertEqual(image[offset:offset + 4], (0xd4200840).to_bytes(4, "little"))

    def test_data_abort(self):
        log = self.boot_pi("smoke-abort", "FAR: 0x0000000000080001")
        self.assertIn("Exception: synchronous EL1 slot 4", log)
        self.assertIn("data abort", log)
        self.assertIn("FAR: 0x0000000000080001", log)
        self.assertNotRegex(log, "Boot complete|Panic")


def qemu_uefi(directory, display, memory_mib):
    args = ["-machine", "virt", "-nic", "none", "-cpu", "cortex-a72", "-m", str(memory_mib),
            "-bios", firmware(),
            "-drive", "id=hd0,file=fat:rw:disk,format=raw,if=none",
            "-device", "virtio-blk-pci,drive=hd0"]
    if display:
        args.extend(["-device", "ramfb"])
    return Qemu(directory, args)


class UefiChecks(MemoryChecks):
    def launch_uefi(self, display, memory_mib, marker, feature=""):
        disk = self.directory / "disk"
        efi = disk / "EFI/BOOT"
        efi.mkdir(parents=True)
        features = "generic-uefi" + (f",{feature}" if feature else "")
        run("cargo", "build", "--locked", "--release", "--target", UEFI,
            "--no-default-features", "--features", features)
        shutil.copy(BUILD_DIR / UEFI / "release/op_sys.efi", efi / "BOOTAA64.EFI")
        vm = self.make_vm(self.directory, display, memory_mib)
        return boot(vm, marker, check_display=display)

    def boot_uefi(self, display, memory_mib=1024, guard=False):
        marker = "FAR: 0x" if guard else "Boot complete"
        log = self.launch_uefi(display, memory_mib, marker, "smoke-guard" if guard else "")
        ranges = self.check_memory(log, "Uefi")
        kinds = {kind for kind, _, _ in ranges}
        self.assertTrue({"BootServices", "Runtime", "Kernel"} <= kinds)
        self.assertEqual("Framebuffer" in kinds, display)
        if display:
            frame = re.search(r"GOP ok .*base=(0x[0-9a-f]+) size=(\d+)", log)
            self.assertIsNotNone(frame)
            base, size = int(frame[1], 16), int(frame[2])
            self.assertIn(("Framebuffer", base & ~4095, (base + size + 4095) & ~4095), ranges)
        usable = sum(end - start for kind, start, end in ranges if kind == "Usable")
        capacity = memory_mib * 1024 * 1024
        self.assertLess(usable, capacity)
        self.assertGreater(usable, capacity // 2)
        self.assertIn("Kluster boot EL1", log)
        self.assertLess(log.index("UEFI boot services exited"), log.index("MMU active:"))
        if guard:
            self.check_guard_fault(log)
        else:
            self.assertNotRegex(log, "Panic:|Exception:")
        return log

    def test_uefi(self):
        log = self.boot_uefi(display=True)
        self.assertRegex(log, r"GOP ok \d+x\d+ stride=\d+")

    def test_uefi_rejects_reserved_image(self):
        log = self.launch_uefi(False, 1024, "Panic: Boot memory discovery failed: Overlap",
                               "smoke-invalid-map")
        self.assertIn("UEFI boot services exited", log)
        self.assertNotRegex(log, "MMU active|Heap ready|Boot complete")

    def test_uefi_heap_guard(self):
        self.boot_uefi(display=False, guard=True)

    def test_uefi_reduced_ram(self):
        self.boot_uefi(display=False, memory_mib=512)

    def test_uefi_without_display(self):
        log = self.boot_uefi(display=False)
        self.assertIn("Display unavailable", log)
        self.assertIn("Boot vectors installed", log)


class QemuUefiTests(UefiChecks, IsolatedTest):
    make_vm = staticmethod(qemu_uefi)


class VirtualBoxTests(UefiChecks, IsolatedTest):
    make_vm = VirtualBox


def core_suite():
    groups = [HostTests, HarnessTests, BuildTests, CoreTests, QemuUefiTests]
    return unittest.TestSuite(unittest.defaultTestLoader.loadTestsFromTestCase(group)
                              for group in groups)


if __name__ == "__main__":
    unittest.main(verbosity=2)
