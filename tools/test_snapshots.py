import json
import struct
import tempfile
import unittest
from pathlib import Path
from unittest import mock

import snapshots


def png(path, width, height):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_bytes(b"\x89PNG\r\n\x1a\n\x00\x00\x00\rIHDR" + struct.pack(">II", width, height) + path.stem.encode())


class CollectTest(unittest.TestCase):
    def test_a_folder_of_one_size_is_collected(self):
        with tempfile.TemporaryDirectory(dir=snapshots.source.ROOT) as root:
            png(Path(root) / "linux" / "orthographic-light" / "0001.png", 1896, 1031)
            png(Path(root) / "linux" / "orthographic-light" / "0002.png", 1896, 1031)
            with mock.patch.object(snapshots, "SHOTS", Path(root)):
                index, fresh = snapshots.collect({})
        self.assertEqual(sorted(index), ["0001", "0002"])
        self.assertEqual(len(fresh), 2)

    def test_a_folder_that_mixes_sizes_stops_the_publish(self):
        with tempfile.TemporaryDirectory(dir=snapshots.source.ROOT) as root:
            png(Path(root) / "linux" / "orthographic-light" / "0001.png", 1896, 1031)
            png(Path(root) / "linux" / "orthographic-light" / "0002.png", 941, 1031)
            with mock.patch.object(snapshots, "SHOTS", Path(root)):
                with self.assertRaisesRegex(RuntimeError, r"linux/orthographic-light mixes PNG sizes: 1896x1031 \(0001\), 941x1031 \(0002\)"):
                    snapshots.collect({})


class WriteTest(unittest.TestCase):
    def test_a_shot_keeps_its_old_png_until_the_new_one_is_uploaded(self):
        old = {"0001": {"web": {"amber-light": "a", "amber-dark": "b"}}}
        index = {"0001": {"web": {"amber-light": "c", "amber-dark": "d"}}, "0002": {"ios": {"orthographic-light": "e"}}}
        with tempfile.TemporaryDirectory(dir=snapshots.source.ROOT) as root:
            path = Path(root) / "snapshots" / "index.json"
            with mock.patch.object(snapshots, "INDEX", path), mock.patch("sys.stdout"):
                snapshots.write(index, old, {"a", "b", "c"})
            written = json.loads(path.read_text(encoding="utf-8"))
        self.assertEqual(written, {"0001": {"web": {"amber-light": "c", "amber-dark": "b"}}})


class ShootWebTest(unittest.TestCase):
    def test_web_shoot_errors_when_packaged_gallery_is_missing(self):
        with tempfile.TemporaryDirectory(dir=snapshots.source.ROOT) as root:
            with mock.patch.object(snapshots, "WEB_GALLERY", Path(root) / "missing"):
                with self.assertRaisesRegex(RuntimeError, r"nsh package --target web -o \.nsh/site"):
                    snapshots.shoot_web(True, 2)

    def test_web_shoot_drives_packaged_gallery_script_and_merges_pages(self):
        with tempfile.TemporaryDirectory(dir=snapshots.source.ROOT) as root:
            base = Path(root)
            gallery = base / "gallery"
            gallery.mkdir()
            (gallery / "index.html").write_text("<html></html>", encoding="utf-8")
            shots = base / "shots"
            run = shots / "run"
            png(shots / "web" / "orthographic-light" / "0002.png", 390, 844)
            seen = []

            def fake_run(cmd, cwd=None):
                seen.append(cmd)
                png(run / "orthographic-light" / "0001.png", 390, 844)
                return mock.Mock(returncode=0)

            with (
                mock.patch.object(snapshots, "WEB_GALLERY", gallery),
                mock.patch.object(snapshots, "SHOTS", shots),
                mock.patch.object(snapshots, "RUN", run),
                mock.patch.object(snapshots.subprocess, "run", side_effect=fake_run),
            ):
                snapshots.shoot("web", False, "emulator-5554", 4, ["0001"])
            self.assertEqual(seen[0][0], "node")
            self.assertIn("--pages", seen[0])
            self.assertTrue((shots / "web" / "orthographic-light" / "0001.png").exists())
            self.assertTrue((shots / "web" / "orthographic-light" / "0002.png").exists())

    def test_a_failed_group_keeps_the_shots_of_the_others(self):
        with tempfile.TemporaryDirectory(dir=snapshots.source.ROOT) as root:
            shots = Path(root)
            run = shots / "run"
            png(shots / "linux" / "orthographic-light" / "0200.png", 1896, 1031)

            def fake_run(cmd, cwd=None, env=None):
                failed = cmd[-1] == "snapshots wide 02"
                if not failed:
                    png(run / "orthographic-light" / "0100.png", 1896, 1031)
                return mock.Mock(returncode=int(failed))

            with (
                mock.patch.object(snapshots, "SHOTS", shots),
                mock.patch.object(snapshots, "RUN", run),
                mock.patch.object(snapshots, "groups", return_value=["01", "02"]),
                mock.patch.object(snapshots.source, "nsh", return_value="nsh"),
                mock.patch.object(snapshots.subprocess, "run", side_effect=fake_run),
            ):
                with self.assertRaisesRegex(RuntimeError, "snapshots wide 02"):
                    snapshots.shoot("linux", False, "emulator-5554", 2)
            kept = {p.name for p in (shots / "linux" / "orthographic-light").glob("*.png")}
            self.assertEqual(kept, {"0100.png", "0200.png"})

    def test_only_the_web_is_shot_in_every_theme(self):
        with self.assertRaisesRegex(ValueError, "only the web"):
            snapshots.shoot("linux", True, "emulator-5554", 1)

    def test_opened_modal_table_is_shared_and_valid(self):
        opened = json.loads((snapshots.source.ROOT / ".snapshots" / "opened.json").read_text(encoding="utf-8"))
        self.assertEqual(sorted(opened), ["0181", "0392"])
        for num, pair in opened.items():
            self.assertEqual(len(pair), 2, num)
            self.assertTrue(all(isinstance(s, str) and s for s in pair))


if __name__ == "__main__":
    unittest.main()
