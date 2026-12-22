"""Record the exact static artifact sizes, hashes and build identity for CI."""

import gzip
import hashlib
import json
from pathlib import Path


root = Path(__file__).resolve().parent.parent / "dist"
manifest = json.loads((root / "version.json").read_text())
assets = []
for path in sorted(root.rglob("*")):
    relative = path.relative_to(root)
    if not path.is_file() or any(part.startswith(".") for part in relative.parts):
        continue
    payload = path.read_bytes()
    assets.append(
        {
            "file": relative.as_posix(),
            "bytes": len(payload),
            "gzip_bytes": len(gzip.compress(payload, mtime=0)),
            "sha256": hashlib.sha256(payload).hexdigest(),
        }
    )
print(json.dumps({"build": manifest["build"], "assets": assets}, indent=2))
