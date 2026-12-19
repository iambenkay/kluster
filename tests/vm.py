"""Headless VM lifecycles and common checks for Kluster boot tests."""

from contextlib import contextmanager
import fcntl
from pathlib import Path
import re
import struct
import subprocess
import time
import uuid


def boot(vm, marker, check_display=False, timeout=30):
    serial = vm.directory / "serial.log"
    with vm.running():
        deadline = time.monotonic() + timeout
        while True:
            log = serial.read_text(errors="replace") if serial.exists() else ""
            if not vm.is_running():
                raise AssertionError(f"Guest exited prematurely\n{log}")
            if marker in log and (not check_display or vm.has_boot_frame()):
                return log
            if time.monotonic() >= deadline:
                expected = "boot framebuffer" if marker in log else repr(marker)
                raise AssertionError(f"Timeout waiting for {expected}\n{log}")
            time.sleep(0.1)


def matches_graphics(pixels, width, height, stride, *, bgr=False, bottom_up=False):
    if min(width, height) <= 550 or len(pixels) != stride * height:
        return False

    def pixel(x, y):
        row = height - 1 - y if bottom_up else y
        start = row * stride + 3 * x
        sample = pixels[start:start + 3]
        return sample[::-1] if bgr else sample

    return (pixel(150, 150) == bytes([255, 0, 0])
            and pixel(350, 350) == bytes([0, 255, 0])
            and pixel(550, 550) == bytes([0, 0, 255])
            and pixel(0, 0) == bytes([255, 255, 255]))


def check_ppm(data):
    header = re.match(rb"P6\s+(\d+)\s+(\d+)\s+255\s", data)
    if not header:
        return False
    width, height = map(int, header.groups())
    return matches_graphics(data[header.end():], width, height, width * 3)


def check_bmp(data):
    if len(data) < 54 or data[:2] != b"BM":
        return False
    offset, header, width, height, planes, bits, compression = struct.unpack_from(
        "<IIiiHHI", data, 10)
    if header < 40 or offset < 14 + header or (planes, bits, compression) != (1, 24, 0):
        return False
    stride = (3 * width + 3) & ~3
    return matches_graphics(data[offset:], width, abs(height), stride,
                            bgr=True, bottom_up=height > 0)


class Qemu:
    def __init__(self, directory, args):
        self.directory = directory
        self.args = args

    @contextmanager
    def running(self):
        command = ["qemu-system-aarch64", "-display", "none", "-serial", "file:serial.log",
                   "-monitor", "stdio", "-no-reboot", *self.args]
        with subprocess.Popen(command, cwd=self.directory, stdin=subprocess.PIPE,
                              stdout=subprocess.DEVNULL) as vm:
            self.process = vm
            try:
                yield
            finally:
                vm.kill()

    def is_running(self):
        return self.process.poll() is None

    def has_boot_frame(self):
        self.process.stdin.write(b"screendump screen.ppm\n")
        self.process.stdin.flush()
        time.sleep(0.2)
        frame = self.directory / "screen.ppm"
        return frame.exists() and check_ppm(frame.read_bytes())


def execute(*args, timeout=30):
    result = subprocess.run(args, text=True, capture_output=True, timeout=timeout)
    if result.returncode:
        raise RuntimeError(f"{args[0]} {args[1]} failed: {result.stderr or result.stdout}")
    return result.stdout


@contextmanager
def exclusive_vm():
    cache = Path.home() / ".cache" / "kluster"
    cache.mkdir(parents=True, exist_ok=True)
    with (cache / "virtualbox.lock").open("a") as lock:
        try:
            fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        except BlockingIOError as error:
            raise RuntimeError("Another test is using kluster-test") from error
        yield


def test_vm_id():
    listing = execute("VBoxManage", "list", "vms")
    match = re.search(r'^"kluster-test" \{([0-9a-fA-F-]+)\}$', listing, re.MULTILINE)
    owner_key = "Kluster/BootTestHarness"
    if match:
        vm_id = match[1]
        owner = execute("VBoxManage", "getextradata", vm_id, owner_key)
        if owner.strip() != "Value: v1":
            raise RuntimeError("Refusing to modify an unrelated VM named kluster-test")
        return vm_id

    vm_id = str(uuid.uuid4())
    execute("VBoxManage", "createvm", "--name=kluster-test", f"--uuid={vm_id}",
            "--platform-architecture=arm", "--ostype=Other_arm64", "--register")
    try:
        execute("VBoxManage", "storagectl", vm_id, "--name=SATA", "--add=sata",
                "--controller=IntelAhci", "--bootable=on", "--portcount=1")
        execute("VBoxManage", "setextradata", vm_id, owner_key, "v1")
    except Exception:
        execute("VBoxManage", "unregistervm", vm_id, "--delete")
        raise
    return vm_id


def check_idle(vm_id):
    info = execute("VBoxManage", "showvminfo", vm_id, "--machinereadable")
    if 'VMState="poweroff"' not in info.splitlines():
        raise RuntimeError("kluster-test must be powered off before running tests")
    if '"SATA-0-0"="none"' not in info.splitlines():
        raise RuntimeError("Expected an empty SATA port on kluster-test")


class VirtualBox:
    def __init__(self, directory, display, memory_mib=1024):
        self.directory = directory
        self.display = display
        self.memory_mib = memory_mib
        self.disk = directory / "boot.vdi"

    def build_disk(self):
        # Keep the manual VM and its fixed disk UUID separate from test media.
        raw = self.directory / "boot.dmg"
        execute("hdiutil", "create", "-srcfolder", self.directory / "disk",
                "-size", "64m", "-fs", "MS-DOS FAT32", "-layout", "NONE",
                "-format", "UDRW", "-volname", "KLUSTER", raw, timeout=60)
        execute("VBoxManage", "convertfromraw", raw, self.disk, "--format", "VDI")

    def configure(self):
        graphics = "qemuramfb" if self.display else "none"
        execute("VBoxManage", "modifyvm", self.id, "--chipset=armv8virtual",
                "--firmware=efi64", f"--memory={self.memory_mib}", "--cpus=1", "--nic1", "none",
                f"--graphicscontroller={graphics}", "--uart1", "0x3F8", "4",
                "--uart-mode1", "file", self.directory / "serial.log")

    def attach(self, medium):
        execute("VBoxManage", "storageattach", self.id, "--storagectl=SATA",
                "--port=0", "--device=0", "--type=hdd", f"--medium={medium}")

    @contextmanager
    def running(self):
        with exclusive_vm():
            self.id = test_vm_id()
            check_idle(self.id)
            self.build_disk()
            self.configure()
            try:
                self.attach(self.disk)
                try:
                    execute("VBoxManage", "startvm", self.id, "--type=headless")
                    yield
                finally:
                    self.power_off()
                    self.attach("none")
                    execute("VBoxManage", "closemedium", "disk", self.disk)
            finally:
                execute("VBoxManage", "modifyvm", self.id, "--uart-mode1", "disconnected",
                        "--graphicscontroller=qemuramfb", "--memory=1024")

    def is_running(self):
        return f"{{{self.id}}}" in execute("VBoxManage", "list", "runningvms")

    def power_off(self):
        if self.is_running():
            execute("VBoxManage", "controlvm", self.id, "poweroff")
        # The headless frontend releases the configuration lock asynchronously.
        deadline = time.monotonic() + 10
        while time.monotonic() < deadline:
            info = execute("VBoxManage", "showvminfo", self.id, "--machinereadable")
            if 'VMState="poweroff"' in info.splitlines() and "SessionName=" not in info:
                return
            time.sleep(0.2)
        raise RuntimeError("kluster-test did not power off in time")

    def has_boot_frame(self):
        png = self.directory / "screen.png"
        bmp = self.directory / "screen.bmp"
        execute("VBoxManage", "controlvm", self.id, "screenshotpng", png)
        execute("sips", "-s", "format", "bmp", png, "--out", bmp)
        return check_bmp(bmp.read_bytes())
