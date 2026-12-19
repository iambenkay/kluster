"""Regression tests for the VM harness. These never launch a real guest."""

from contextlib import nullcontext
from pathlib import Path
import struct
import tempfile
import unittest
from unittest.mock import call, patch

import vm


class HarnessTests(unittest.TestCase):
    def test_reuses_only_marked_vm(self):
        listing = '"kluster" {1111}\n"kluster-test" {2222}\n'
        with patch("vm.execute", side_effect=[listing, "Value: v1\n"]) as execute:
            self.assertEqual(vm.test_vm_id(), "2222")
            self.assertEqual(execute.call_args_list, [
                call("VBoxManage", "list", "vms"),
                call("VBoxManage", "getextradata", "2222", "Kluster/BootTestHarness"),
            ])
        with patch("vm.execute", side_effect=[listing, "No value set!"]):
            with self.assertRaisesRegex(RuntimeError, "unrelated VM"):
                vm.test_vm_id()

    def test_rejects_running_saved_or_occupied_vm(self):
        for state, disk in [("running", "none"), ("saved", "none"), ("poweroff", "other.vdi")]:
            info = f'VMState="{state}"\n"SATA-0-0"="{disk}"'
            with self.subTest(state=state, disk=disk), patch("vm.execute", return_value=info):
                with self.assertRaises(RuntimeError):
                    vm.check_idle("2222")

    def test_timeout_releases_only_test_resources(self):
        with tempfile.TemporaryDirectory() as directory:
            guest = vm.VirtualBox(Path(directory), True)
            idle = 'VMState="poweroff"\n"SATA-0-0"="none"'
            with (patch("vm.exclusive_vm", return_value=nullcontext()),
                  patch("vm.test_vm_id", return_value="2222"),
                  patch("vm.execute", return_value=idle) as execute,
                  patch.object(guest, "is_running", return_value=True)):
                with self.assertRaisesRegex(AssertionError, "Timeout"):
                    vm.boot(guest, "missing", timeout=0)
            execute.assert_any_call("VBoxManage", "controlvm", "2222", "poweroff")
            execute.assert_any_call("VBoxManage", "storageattach", "2222", "--storagectl=SATA",
                                    "--port=0", "--device=0", "--type=hdd", "--medium=none")
            execute.assert_any_call("VBoxManage", "closemedium", "disk", guest.disk)
            self.assertFalse(any("unregistervm" in c.args for c in execute.call_args_list))

    def test_blank_truncated_and_malformed_frames_fail(self):
        self.assertFalse(vm.check_ppm(b"P6\n800 600\n255\npartial"))
        self.assertFalse(vm.check_bmp(b"BM"))
        self.assertFalse(vm.check_bmp(bytes(54)))
        self.assertFalse(vm.check_ppm(b"P6\n640 640\n255\n" + bytes(640 * 640 * 3)))

    def test_padded_bmp_orientation_and_bgr_order(self):
        width, height = 551, 600
        stride = 1656
        for signed_height in (height, -height):
            data = bytearray(54 + height * stride)
            data[:2] = b"BM"
            struct.pack_into("<IIiiHHI", data, 10, 54, 40, width, signed_height, 1, 24, 0)
            for pos, bgr in [(0, b"\xff\xff\xff"), (150, b"\0\0\xff"),
                             (350, b"\0\xff\0"), (550, b"\xff\0\0")]:
                row = pos if signed_height < 0 else height - 1 - pos
                index = 54 + row * stride + pos * 3
                data[index:index + 3] = bgr
            self.assertTrue(vm.check_bmp(data))
            data[index] = 0
            self.assertFalse(vm.check_bmp(data))
