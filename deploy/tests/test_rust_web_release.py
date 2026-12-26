import base64
import hashlib
import importlib.util
import io
import json
import tempfile
import unittest
import zipfile
from pathlib import Path
from unittest.mock import patch

spec = importlib.util.spec_from_file_location("release", Path(__file__).parents[1] / "rust-web-release.py")
release = importlib.util.module_from_spec(spec)
spec.loader.exec_module(release)


class StaticReleaseTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.store = release.Releases(self.root / "www")
        self.store.initialize()

    def artifact(self, build, suffix, *, wasm_payload=None):
        source = self.root / f"source-{build}"
        source.mkdir()
        wasm = f"guru-web-{suffix}_bg.wasm"
        data = {
            wasm: wasm_payload or b"\0asm\x01\0\0\0" + build.encode(),
            f"guru-web-{suffix}.js": b"export {};",
            f"styles-{suffix}.css": b"body {}",
        }
        html = []
        for name, payload in data.items():
            (source / name).write_bytes(payload)
            digest = base64.b64encode(hashlib.sha384(payload).digest()).decode()
            html.append(f'<link href="/{name}" integrity="sha384-{digest}">')
        (source / "index.html").write_text("\n".join(html))
        (source / "version.json").write_text(json.dumps({"build": build}))
        prepared = self.root / f"prepared-{build}"
        release.prepare(source, prepared)
        return prepared, wasm

    def test_publish_and_rollback_preserve_old_assets(self):
        one, old_wasm = self.artifact("build-one", "1111111111111111")
        two, new_wasm = self.artifact("build-two", "2222222222222222")
        self.store.publish(one)
        self.assertEqual(self.store.current(), "build-one")
        self.store.publish(two)
        self.assertEqual(self.store.current(), "build-two")
        self.assertEqual(self.store.previous("build-two"), "build-one")
        self.assertEqual((self.store.active / old_wasm).stat().st_ino,
                         (self.store.directory("build-one") / old_wasm).stat().st_ino)
        self.store.rollback(None)
        self.assertEqual(self.store.current(), "build-one")
        self.assertTrue((self.store.active / new_wasm).is_file())
        self.store.rollback("build-two")
        self.assertEqual(self.store.current(), "build-two")
        self.assertTrue((self.store.active / "index.html").is_file())
        self.assertTrue((self.store.active / old_wasm).is_file())
        self.assertTrue((self.store.active / new_wasm).is_file())
        self.store.publish(one)
        self.assertEqual(self.store.current(), "build-one")

    def test_first_activation_has_no_rollback_target(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        self.assertIsNone(self.store.current())
        self.assertIsNone(self.store.previous(None))
        with self.assertRaisesRegex(ValueError, "No active Rust release"):
            self.store.rollback("build-one")
        self.store.publish(one)
        self.assertIsNone(self.store.previous("build-one"))
        with self.assertRaisesRegex(ValueError, "No previous Rust activation"):
            self.store.rollback(None)
        self.assertEqual(self.store.current(), "build-one")

    def test_initial_publish_can_retry_after_interrupted_switch(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        with patch.object(self.store, "switch", side_effect=OSError("interrupted")):
            with self.assertRaisesRegex(OSError, "interrupted"):
                self.store.publish(one)
        self.assertIsNone(self.store.current())
        self.assertIsNone(self.store.previous(None))
        self.assertTrue(self.store.directory("build-one").is_dir())
        self.store.publish(one)
        self.assertEqual(self.store.current(), "build-one")
        self.assertIsNone(self.store.previous("build-one"))

    def test_invalid_active_path_is_not_replaced(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        self.store.active.mkdir()
        with self.assertRaisesRegex(ValueError, "Missing version.json"):
            self.store.publish(one)
        self.assertTrue(self.store.active.is_dir())
        self.assertFalse(self.store.directory("build-one").exists())
        self.store.active.rmdir()
        self.store.active.symlink_to(self.store.directory("missing"))
        with self.assertRaisesRegex(ValueError, "Active Rust release directory is missing"):
            self.store.publish(one)
        self.assertTrue(self.store.active.is_symlink())
        self.assertFalse(self.store.directory("build-one").exists())

    def test_missing_active_path_after_existing_transition_is_an_error(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        two, _ = self.artifact("build-two", "2222222222222222")
        three, _ = self.artifact("build-three", "3333333333333333")
        self.store.publish(one)
        self.store.publish(two)
        self.store.active.unlink()
        with self.assertRaisesRegex(ValueError, "Active Rust release is missing"):
            self.store.publish(three)
        self.assertFalse(self.store.directory("build-three").exists())

    def test_unavailable_predecessor_cannot_be_activated(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        self.store.publish(one)
        release.atomic_json(self.store.state, {"from": "expired-build", "to": "build-one", "previous": None})
        self.assertIsNone(self.store.previous("build-one"))
        with self.assertRaisesRegex(ValueError, "No previous Rust activation"):
            self.store.rollback(None)
        with self.assertRaisesRegex(ValueError, "Artifact root must be a directory"):
            self.store.rollback("expired-build")
        self.assertEqual(self.store.current(), "build-one")

    def test_rollback_rejects_tampered_release(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        two, _ = self.artifact("build-two", "2222222222222222")
        self.store.publish(one)
        self.store.publish(two)
        (self.store.directory("build-one") / "index.html").write_text("tampered")
        with self.assertRaisesRegex(ValueError, "Artifact verification failed"):
            self.store.rollback(None)
        self.assertEqual(self.store.current(), "build-two")

    def test_transfer_tamper_and_missing_asset_do_not_activate(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        two, wasm = self.artifact("build-two", "2222222222222222")
        self.store.publish(one)
        (two / "content" / wasm).write_bytes(b"tampered")
        with self.assertRaisesRegex(ValueError, "Artifact verification failed"):
            self.store.publish(two)
        (two / "content" / wasm).unlink()
        with self.assertRaisesRegex(ValueError, "Missing artifact file"):
            self.store.publish(two)
        self.assertEqual(self.store.current(), "build-one")
        self.assertFalse(self.store.directory("build-two").exists())

    def test_fingerprint_collision_does_not_leave_invalid_release(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        two, _ = self.artifact("build-two", "1111111111111111")
        self.store.publish(one)
        with self.assertRaisesRegex(ValueError, "Fingerprint collision"):
            self.store.publish(two)
        self.assertEqual(self.store.current(), "build-one")
        self.assertFalse(self.store.directory("build-two").exists())

    def test_existing_build_id_cannot_be_replaced(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        self.store.publish(one)
        source = self.root / "source-build-one"
        (source / "version.json").write_text(json.dumps({"build": "build-one", "other": 1}))
        different = self.root / "prepared-different"
        release.prepare(source, different)
        with self.assertRaisesRegex(ValueError, "already has different contents"):
            self.store.publish(different)
        self.assertEqual(self.store.current(), "build-one")
        self.assertEqual(json.loads((self.store.active / "version.json").read_text()), {"build": "build-one"})

    def test_adopt_flat_existing_release(self):
        one, old_wasm = self.artifact("build-one", "1111111111111111")
        two, _ = self.artifact("build-two", "2222222222222222")
        manifest = json.loads((one / "manifest.json").read_text())
        self.store.active.mkdir()
        release.copy_artifact(one / "content", self.store.active, manifest)
        self.store.publish(two)
        self.assertEqual(self.store.previous("build-two"), "build-one")
        self.assertTrue((self.store.active / old_wasm).is_file())
        self.store.rollback(None)
        self.assertEqual(self.store.current(), "build-one")

    def test_conflicting_flat_build_is_rejected_before_adoption(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        manifest = json.loads((one / "manifest.json").read_text())
        self.store.active.mkdir()
        release.copy_artifact(one / "content", self.store.active, manifest)
        source = self.root / "source-build-one"
        (source / "version.json").write_text(json.dumps({"build": "build-one", "other": 1}))
        different = self.root / "prepared-different"
        release.prepare(source, different)
        with self.assertRaisesRegex(ValueError, "already has different contents"):
            self.store.publish(different)
        self.assertFalse(self.store.active.is_symlink())
        self.assertFalse(self.store.directory("build-one").exists())
        self.assertEqual(json.loads((self.store.active / "version.json").read_text()), {"build": "build-one"})

    def test_invalid_build_reference_and_path(self):
        with self.assertRaisesRegex(ValueError, "Build ID is missing"):
            self.artifact("build-one", "1111111111111111", wasm_payload=b"\0asm")
        for path in ("../outside", "/absolute", ".", "", None):
            with self.subTest(path=path):
                with self.assertRaises(ValueError):
                    release.safe_path(path)

    def test_missing_and_invalid_browser_integrity_are_rejected(self):
        _, wasm = self.artifact("build-one", "1111111111111111")
        source = self.root / "source-build-one"
        html = (source / "index.html").read_text()
        first, rest = html.split("\n", 1)
        (source / "index.html").write_text(f'<link href="/{wasm}">\n{rest}')
        with self.assertRaisesRegex(ValueError, "Missing browser asset integrity"):
            release.manifest_for(source)
        first = first.replace('">', ' sha512-invalid">')
        (source / "index.html").write_text(f'{first}\n{rest}')
        with self.assertRaisesRegex(ValueError, "Asset integrity check failed"):
            release.manifest_for(source)

    def uploaded_release(self, commit, prepared):
        packet = io.BytesIO()
        with zipfile.ZipFile(packet, "w") as archive:
            for file in prepared.rglob("*"):
                if file.is_file():
                    archive.write(file, file.relative_to(prepared))
        return io.BytesIO(commit.encode("ascii") + b"\n" + packet.getvalue())

    def test_receive_current_main_once_and_preserve_manual_rollback(self):
        commit = "1" * 40
        previous, _ = self.artifact("build-previous", "aaaaaaaaaaaaaaaa")
        prepared, _ = self.artifact(commit[:12] + "-1-1", "bbbbbbbbbbbbbbbb")
        self.store.publish(previous)
        with patch.object(release, "current_main", return_value=commit):
            self.assertIn("Activated:", release.receive(self.store, self.uploaded_release(commit, prepared)))
            self.assertEqual(self.store.current(), commit[:12] + "-1-1")
            self.store.rollback(None)
            self.assertIn("Skip", release.receive(self.store, self.uploaded_release(commit, prepared)))
            self.assertEqual(self.store.current(), "build-previous")

    def test_receive_rejects_stale_or_mismatched_release(self):
        commit = "1" * 40
        prepared, _ = self.artifact(commit[:12] + "-1-1", "aaaaaaaaaaaaaaaa")
        with patch.object(release, "current_main", return_value="2" * 40):
            self.assertIn("Skipped superseded", release.receive(self.store, self.uploaded_release(commit, prepared)))
        self.assertIsNone(self.store.current())
        with self.assertRaisesRegex(ValueError, "Build ID does not match"):
            release.receive(self.store, self.uploaded_release("2" * 40, prepared))

    def test_receive_rejects_unsafe_archive(self):
        commit = "1" * 40
        packet = io.BytesIO()
        with zipfile.ZipFile(packet, "w") as archive:
            archive.writestr("content/../../outside", "invalid entry")
        with self.assertRaisesRegex(ValueError, "Unsafe artifact path"):
            release.receive(self.store, io.BytesIO(commit.encode() + b"\n" + packet.getvalue()))
        self.assertFalse((self.root / "outside").exists())
        self.assertIsNone(self.store.current())

    def test_interrupted_transition_preserves_previous(self):
        one, _ = self.artifact("build-one", "1111111111111111")
        two, _ = self.artifact("build-two", "2222222222222222")
        three, _ = self.artifact("build-three", "3333333333333333")
        self.store.publish(one)
        self.store.publish(two)
        with patch.object(self.store, "switch", side_effect=OSError("interrupted")):
            with self.assertRaisesRegex(OSError, "interrupted"):
                self.store.publish(three)
        self.assertEqual(self.store.previous(self.store.current()), "build-one")
        self.store.publish(three)
        self.assertEqual(self.store.current(), "build-three")
        self.assertEqual(self.store.previous("build-three"), "build-two")


if __name__ == "__main__":
    unittest.main()
