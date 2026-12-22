"""Loopback-only SPA server for production artifact browser tests."""

import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit


class SpaHandler(SimpleHTTPRequestHandler):
    extensions_map = {**SimpleHTTPRequestHandler.extensions_map, ".wasm": "application/wasm"}

    def send_head(self):
        path = urlsplit(self.path).path
        if (
            "text/html" in self.headers.get("Accept", "")
            and not Path(path).suffix
            and not Path(self.translate_path(path)).exists()
        ):
            self.path = "/index.html"
        return super().send_head()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--port", type=int, default=5188)
    args = parser.parse_args()
    root = Path(__file__).resolve().parent.parent / "dist"
    if not all((root / name).is_file() for name in ("index.html", "version.json")):
        raise SystemExit("Build the Rust frontend before serving its artifacts")

    def handler(*handler_args, **kwargs):
        return SpaHandler(*handler_args, directory=str(root), **kwargs)

    with ThreadingHTTPServer(("127.0.0.1", args.port), handler) as server:
        print(f"Serving static Rust frontend at http://127.0.0.1:{args.port}", flush=True)
        server.serve_forever()


if __name__ == "__main__":
    main()
