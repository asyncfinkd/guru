#!/usr/bin/env python3
"""Prepare, verify, publish and roll back complete static GURU Rust releases."""

import argparse
import base64
import fcntl
import hashlib
import json
import os
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import uuid
import zipfile
from html.parser import HTMLParser
from pathlib import Path, PurePosixPath
from urllib.parse import unquote, urlsplit

BUILD_ID = re.compile(r"[A-Za-z0-9][A-Za-z0-9._-]{0,127}\Z")
FINGERPRINT = re.compile(r"[-.][0-9a-f]{8,64}(?:_bg)?\.[A-Za-z0-9]+\Z")
GITHUB_MAIN = "https://github.com/asyncfinkd/guru.git"
ARCHIVE_LIMIT = 128 * 1024 * 1024
ARTIFACT_LIMIT = 256 * 1024 * 1024


def require(condition, message):
    if not condition:
        raise ValueError(message)


def safe_path(name):
    require(isinstance(name, str) and name not in ("", "."), f"Unsafe artifact path: {name!r}")
    path = PurePosixPath(name)
    require(
        not path.is_absolute()
        and path.as_posix() == name
        and all(part not in ("", ".", "..") and not part.startswith(".") for part in path.parts)
        and not any(ord(char) < 32 or char == "\\" for char in name),
        f"Unsafe artifact path: {name!r}",
    )
    return path


def build_id(value):
    require(isinstance(value, str) and BUILD_ID.fullmatch(value), "Invalid release build ID")
    return value


def fingerprinted(name):
    return bool(FINGERPRINT.search(PurePosixPath(name).name))


def file_digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


def files(root):
    require(root.is_dir() and not root.is_symlink(), f"Artifact root must be a directory: {root}")
    result = {}
    for directory, dirs, names in os.walk(root):
        for name in sorted(dirs + names):
            path = Path(directory) / name
            relative = path.relative_to(root).as_posix()
            require(not path.is_symlink(), f"Artifact contains a symlink: {relative}")
            if relative == ".trunk-lock" and path.is_file() and path.stat().st_size == 0:
                continue
            safe_path(relative)
            if path.is_file():
                result[relative] = path
            else:
                require(path.is_dir(), f"Unsupported artifact entry: {relative}")
    return result


class AssetLinks(HTMLParser):
    def __init__(self):
        super().__init__()
        self.links = []

    def handle_starttag(self, tag, attrs):
        attrs = dict(attrs)
        raw = attrs.get("href") if tag == "link" else attrs.get("src") if tag == "script" else None
        if not raw:
            return
        url = urlsplit(raw)
        if url.scheme or url.netloc or not url.path:
            return
        name = unquote(url.path).removeprefix("/")
        self.links.append((safe_path(name).as_posix(), attrs.get("integrity")))


def verify_index(root, assets, build):
    require("index.html" in assets and "version.json" in assets, "Missing index.html or version.json")
    version = json.loads((root / "version.json").read_text())
    require(version.get("build") == build, "Release version.json does not match manifest")
    parser = AssetLinks()
    parser.feed((root / "index.html").read_text())
    extensions = set()
    embedded = False
    for name, integrity in parser.links:
        require(name in assets, f"index.html references missing asset: {name}")
        path = root / name
        extension = path.suffix.lower()
        payload = path.read_bytes()
        require(payload, f"Referenced asset is empty: {name}")
        if extension in (".js", ".wasm", ".css"):
            require(fingerprinted(name), f"Expected fingerprinted browser asset: {name}")
            require(integrity, f"Missing browser asset integrity: {name}")
            extensions.add(extension)
        if extension == ".wasm":
            require(payload.startswith(b"\0asm"), f"Invalid WASM asset: {name}")
        if extension in (".wasm", ".js") and build.encode() in payload:
            embedded = True
        if integrity:
            candidates = {}
            for item in integrity.split():
                algorithm, _, encoded = item.partition("-")
                if algorithm in ("sha256", "sha384", "sha512"):
                    candidates.setdefault(algorithm, []).append(encoded)
            require(candidates, f"Unsupported asset integrity: {name}")
            strongest = max(candidates, key=lambda algorithm: int(algorithm.removeprefix("sha")))
            expected = base64.b64encode(hashlib.new(strongest, payload).digest()).decode()
            require(expected in candidates[strongest], f"Asset integrity check failed: {name}")
    require({".js", ".wasm", ".css"}.issubset(extensions), "Missing JS, WASM or CSS reference in index.html")
    require(embedded, "Build ID is missing from the application assets")


def manifest_for(root):
    paths = files(root)
    require("version.json" in paths, "Missing version.json")
    build = build_id(json.loads(paths["version.json"].read_text()).get("build"))
    assets = [
        {"file": name, "bytes": path.stat().st_size, "sha256": file_digest(path)}
        for name, path in sorted(paths.items())
    ]
    verify_index(root, paths, build)
    return {"schema": 1, "build": build, "assets": assets}


def verify(root, manifest, *, retained=False):
    require(manifest.get("schema") == 1, "Unsupported release manifest")
    build = build_id(manifest.get("build"))
    paths = files(root)
    expected = {}
    for entry in manifest["assets"]:
        name = safe_path(entry["file"]).as_posix()
        require(name not in expected, f"Duplicate manifest entry: {name}")
        require(name in paths, f"Missing artifact file: {name}")
        path = paths[name]
        require(path.stat().st_size == entry["bytes"] and file_digest(path) == entry["sha256"], f"Artifact verification failed: {name}")
        expected[name] = path
    extras = paths.keys() - expected.keys()
    require(not extras or (retained and all(fingerprinted(name) for name in extras)), f"Unexpected artifact files: {sorted(extras)}")
    verify_index(root, expected, build)
    return manifest


def copy_artifact(source, target, manifest):
    for entry in manifest["assets"]:
        name = safe_path(entry["file"])
        path = target / name
        path.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(source / name, path)
        path.chmod(0o644)
        with path.open("rb") as file:
            os.fsync(file.fileno())
    for directory, _, _ in os.walk(target, topdown=False):
        Path(directory).chmod(0o755)
        sync_directory(Path(directory))
    verify(target, manifest)


def prepare(source, destination):
    manifest = manifest_for(source)
    destination.mkdir(parents=True, exist_ok=True)
    content = destination / "content"
    content.mkdir()
    copy_artifact(source, content, manifest)
    (destination / "manifest.json").write_text(json.dumps(manifest, indent=2) + "\n")
    return manifest["build"]


def sync_directory(directory):
    fd = os.open(directory, os.O_DIRECTORY)
    try:
        os.fsync(fd)
    finally:
        os.close(fd)


def atomic_json(path, value):
    temp = path.with_name(f".{path.name}.{uuid.uuid4().hex}")
    try:
        with temp.open("x") as file:
            json.dump(value, file, indent=2)
            file.write("\n")
            file.flush()
            os.fsync(file.fileno())
        temp.chmod(0o644)
        os.replace(temp, path)
        sync_directory(path.parent)
    finally:
        temp.unlink(missing_ok=True)


class Releases:
    def __init__(self, base):
        self.base = base.resolve()
        self.active = self.base / "guru-rust"
        self.releases = self.base / "guru-rust-releases"
        self.manifests = self.releases / ".manifests"
        self.state = self.releases / ".activation.json"

    def initialize(self):
        require(not self.releases.is_symlink(), "Release storage must be a real directory")
        require(not self.manifests.is_symlink(), "Manifest storage must be a real directory")
        self.manifests.mkdir(parents=True, exist_ok=True)
        self.releases.chmod(0o755)
        self.manifests.chmod(0o755)

    def directory(self, build):
        return self.releases / build_id(build)

    def current(self):
        if self.active.is_symlink():
            target = self.active.resolve()
            require(target.parent == self.releases.resolve(), "Active symlink points outside Rust release storage")
            require(target.is_dir(), "Active Rust release directory is missing")
            build = build_id(target.name)
            self.manifest(build, record=False)
            return build
        if not self.active.exists():
            if self.state.is_file():
                transition = json.loads(self.state.read_text())
                require(transition["from"] is None, "Active Rust release is missing from an existing deployment")
            return None
        require(self.active.is_dir(), "Active path is not a directory or release symlink")
        return manifest_for(self.active)["build"]

    def previous(self, current):
        if current is None or not self.state.is_file():
            return None
        transition = json.loads(self.state.read_text())
        if transition["to"] == current:
            previous = transition["from"]
        elif transition["from"] == current:
            previous = transition["previous"]
        else:
            return None
        if not isinstance(previous, str) or not BUILD_ID.fullmatch(previous):
            return None
        directory = self.directory(previous)
        if directory.is_symlink() or not directory.is_dir():
            return None
        return previous

    def manifest(self, build, *, record=True):
        path = self.manifests / f"{build_id(build)}.json"
        directory = self.directory(build)
        if path.is_file():
            manifest = verify(directory, json.loads(path.read_text()), retained=True)
        else:
            manifest = manifest_for(directory)
            require(manifest["build"] == build, "Existing release directory does not match build ID")
            if record:
                atomic_json(path, manifest)
        require(manifest["build"] == build, "Release manifest does not match directory")
        return manifest

    def install(self, source, manifest):
        build = build_id(manifest["build"])
        target = self.directory(build)
        if target.exists():
            require(self.manifest(build) == manifest, f"Build ID {build} already has different contents")
            return
        stage = Path(tempfile.mkdtemp(prefix=".install-", dir=self.releases))
        try:
            copy_artifact(source, stage, manifest)
            os.rename(stage, target)
            sync_directory(self.releases)
            atomic_json(self.manifests / f"{build}.json", manifest)
        finally:
            if stage.exists():
                shutil.rmtree(stage)

    def switch(self, target):
        link = self.base / f".guru-rust-link-{uuid.uuid4().hex}"
        try:
            link.symlink_to(target, target_is_directory=True)
            os.replace(link, self.active)
            sync_directory(self.base)
        finally:
            link.unlink(missing_ok=True)

    def adopt_flat(self):
        if self.active.is_symlink() or not self.active.is_dir():
            return
        manifest = manifest_for(self.active)
        self.install(self.active, manifest)
        # Preserve a previously deployed flat directory instead of discarding it.
        backup = self.releases / f".legacy-flat-{uuid.uuid4().hex}"
        os.rename(self.active, backup)
        try:
            self.switch(self.directory(manifest["build"]))
        except Exception:
            if not self.active.exists():
                os.rename(backup, self.active)
            raise

    def collect_retained_assets(self):
        assets = {}
        for directory in sorted(self.releases.iterdir()):
            if not directory.is_dir() or directory.is_symlink() or not BUILD_ID.fullmatch(directory.name):
                continue
            manifest = self.manifest(directory.name)
            for entry in manifest["assets"]:
                name = entry["file"]
                if not fingerprinted(name):
                    continue
                source = directory / name
                digest = entry["sha256"]
                if name in assets:
                    require(assets[name][1] == digest, f"Fingerprint collision: {name}")
                else:
                    assets[name] = (source, digest)
        return assets

    def link_retained_assets(self, target, assets):
        for name, (source, digest) in assets.items():
            destination = target / name
            if destination.exists():
                require(file_digest(destination) == digest, f"Fingerprint collision: {name}")
                continue
            destination.parent.mkdir(parents=True, exist_ok=True)
            if source.stat().st_mode & stat.S_IROTH:
                os.link(source, destination)
            else:
                shutil.copyfile(source, destination)
                destination.chmod(0o644)
                with destination.open("rb") as file:
                    os.fsync(file.fileno())
        for directory, _, _ in os.walk(target, topdown=False):
            Path(directory).chmod(0o755)
            sync_directory(Path(directory))

    def activate(self, build, current):
        target = self.directory(build)
        self.link_retained_assets(target, self.collect_retained_assets())
        if current == build and self.active.is_symlink():
            return
        # Write transition first. If interrupted before the symlink switch, the
        # active path still determines the previous valid rollback target.
        atomic_json(self.state, {"from": current, "to": build, "previous": self.previous(current)})
        self.switch(target)

    def publish(self, prepared):
        manifest = json.loads((prepared / "manifest.json").read_text())
        verify(prepared / "content", manifest)
        current = self.current()
        if current == manifest["build"] and not self.active.is_symlink():
            require(manifest_for(self.active) == manifest, f"Build ID {current} already has different contents")
        self.adopt_flat()
        retained = self.collect_retained_assets()
        for entry in manifest["assets"]:
            if entry["file"] in retained:
                require(retained[entry["file"]][1] == entry["sha256"], f"Fingerprint collision: {entry['file']}")
        self.install(prepared / "content", manifest)
        self.activate(manifest["build"], current)
        return manifest["build"]

    def rollback(self, build):
        current = self.current()
        require(current is not None, "No active Rust release to roll back")
        target = build if build is not None else self.previous(current)
        require(target is not None, "No previous Rust activation recorded; select a retained Rust build")
        self.manifest(target)
        self.adopt_flat()
        self.activate(target, current)
        return target


def extract_prepared(source, root):
    with zipfile.ZipFile(source) as archive:
        files = archive.infolist()
        require(len(files) <= 512, "Too many entries in the release archive")
        require(sum(entry.file_size for entry in files) <= ARTIFACT_LIMIT, "Release archive is too large")
        for entry in files:
            name = safe_path(entry.filename)
            require(
                name == PurePosixPath("manifest.json")
                or (len(name.parts) > 1 and name.parts[0] == "content"),
                f"Unexpected release archive entry: {name}",
            )
            mode = entry.external_attr >> 16
            require(stat.S_IFMT(mode) in (0, stat.S_IFREG), f"Invalid release archive entry: {name}")
            target = root / name
            target.parent.mkdir(parents=True, exist_ok=True)
            with archive.open(entry) as incoming, target.open("xb") as file:
                shutil.copyfileobj(incoming, file)


def current_main():
    result = subprocess.run(
        ["git", "ls-remote", "--refs", GITHUB_MAIN, "refs/heads/main"],
        capture_output=True,
        text=True,
        check=True,
        timeout=20,
    )
    fields = result.stdout.split()
    require(len(fields) == 2 and fields[1] == "refs/heads/main", "Cannot resolve GitHub main")
    return fields[0]


def receive(releases, incoming):
    commit = incoming.readline(42).decode("ascii").removesuffix("\n")
    require(re.fullmatch(r"[a-f0-9]{40}", commit), "Expected a full GitHub commit SHA")
    releases.initialize()
    with (releases.releases / ".github-upload.lock").open("a") as upload_lock:
        fcntl.flock(upload_lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        return publish_upload(releases, incoming, commit)


def publish_upload(releases, incoming, commit):
    with tempfile.TemporaryDirectory(prefix="guru-rust-upload-") as directory:
        stage = Path(directory)
        with tempfile.TemporaryFile(dir=stage) as archive:
            received = 0
            while chunk := incoming.read(1024 * 1024):
                received += len(chunk)
                require(received <= ARCHIVE_LIMIT, "Release upload is too large")
                archive.write(chunk)
            archive.seek(0)
            extract_prepared(archive, stage)

        manifest = json.loads((stage / "manifest.json").read_text())
        require(build_id(manifest["build"]).startswith(commit[:12] + "-"), "Build ID does not match the commit")
        deployment = releases.releases / ".github-activation.json"
        with (releases.releases / ".publish.lock").open("a") as lock:
            fcntl.flock(lock, fcntl.LOCK_EX)
            if deployment.exists() and json.loads(deployment.read_text())["commit"] == commit:
                require(releases.current() is not None, "Published commit has no active Rust release")
                return f"Skipped already published commit {commit}"
            if current_main() != commit:
                return f"Skipped superseded commit {commit}"
            result = releases.publish(stage)
            atomic_json(deployment, {"commit": commit, "build": result})
            return f"Activated: {result}"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--root", type=Path, default=Path("/var/www"))
    commands = parser.add_subparsers(dest="command", required=True)
    preparation = commands.add_parser("prepare")
    preparation.add_argument("source", type=Path)
    preparation.add_argument("destination", type=Path)
    publication = commands.add_parser("publish")
    publication.add_argument("prepared", type=Path)
    rollback = commands.add_parser("rollback")
    rollback.add_argument("build", nargs="?")
    commands.add_parser("status")
    commands.add_parser("receive")
    args = parser.parse_args()
    if args.command == "prepare":
        print(prepare(args.source, args.destination))
        return
    releases = Releases(args.root)
    if args.command == "receive":
        print(receive(releases, sys.stdin.buffer))
        return
    if args.command == "status":
        current = releases.current()
        print(json.dumps({"current": current, "previous": releases.previous(current)}))
        return
    releases.initialize()
    with (releases.releases / ".publish.lock").open("a") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX)
        result = releases.publish(args.prepared) if args.command == "publish" else releases.rollback(args.build)
        print(f"Activated: {result}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.SubprocessError, zipfile.BadZipFile) as error:
        raise SystemExit(f"Rust web release: {error}") from error
