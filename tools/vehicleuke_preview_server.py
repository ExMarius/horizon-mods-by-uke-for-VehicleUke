#!/usr/bin/env python3
"""Serve the VehicleUke studio at / and its current local packages."""
import argparse
import subprocess
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
STUDIO = ROOT / 'docs' / 'vehicleuke'
DOWNLOADS = ROOT / 'files' / 'vehicleuke'
ARTIFACTS = {'vehicleuke-0.2.1-preview.hmod', 'vehicleuke-0.2.1-preview.zip', 'vehicleuke-0.2.2-preview.hmod', 'vehicleuke-0.2.2-preview.zip', 'vehicleuke-0.2.3-preview.hmod', 'vehicleuke-0.2.3-preview.zip', 'vehicleuke-0.2.4-preview.hmod', 'vehicleuke-0.2.4-preview.zip', 'vehicleuke-0.2.5-preview.hmod', 'vehicleuke-0.2.5-preview.zip'}
PREFIXES = ('/downloads/', '/files/vehicleuke/', '/native/vehicleuke/target/horizon-mod/')


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(STUDIO), **kwargs)

    def translate_path(self, path):
        path = unquote(urlsplit(path).path)
        if path == '/docs/vehicleuke':
            path = '/'
        elif path.startswith('/docs/vehicleuke/'):
            path = path[len('/docs/vehicleuke'):]
        if path.startswith('/') and path[1:] in ARTIFACTS:
            return str(DOWNLOADS / path[1:])
        for prefix in PREFIXES:
            if path.startswith(prefix):
                name = path[len(prefix):]
                if name in ARTIFACTS:
                    return str(DOWNLOADS / name)
                return str(DOWNLOADS / '__not_found__')
        return super().translate_path(path)

    def list_directory(self, path):
        self.send_error(404, 'File not found')
        return None

    def copyfile(self, source, outputfile):
        try:
            super().copyfile(source, outputfile)
        except (BrokenPipeError, ConnectionResetError):
            pass

    def end_headers(self):
        self.send_header('Cache-Control', 'no-store')
        name = unquote(urlsplit(self.path).path).rsplit('/', 1)[-1]
        if name in ARTIFACTS:
            self.send_header('Content-Disposition', f'attachment; filename="{name}"')
        super().end_headers()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--host', default='0.0.0.0')
    parser.add_argument('--port', type=int, default=4173)
    args = parser.parse_args()
    subprocess.run(
        [sys.executable, str(ROOT / 'tools' / 'vehicleuke_package.py'), '--output', str(DOWNLOADS)],
        check=True,
    )
    with ThreadingHTTPServer((args.host, args.port), Handler) as server:
        print(f'VehicleUke studio: http://{args.host}:{args.port}/', flush=True)
        server.serve_forever()


if __name__ == '__main__':
    main()
