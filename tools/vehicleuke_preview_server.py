#!/usr/bin/env python3
"""Serve the VehicleUke studio at / and its current local packages, with live model updates."""
import argparse
import hashlib
import json
import os
import shutil
import subprocess
import sys
import tempfile
import threading
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import unquote, urlsplit

ROOT = Path(__file__).resolve().parents[1]
STUDIO = ROOT / 'docs' / 'vehicleuke'
DOWNLOADS = ROOT / 'files' / 'vehicleuke'
ARTIFACTS = {'vehicleuke-0.2.1-preview.hmod', 'vehicleuke-0.2.1-preview.zip', 'vehicleuke-0.2.2-preview.hmod', 'vehicleuke-0.2.2-preview.zip', 'vehicleuke-0.2.3-preview.hmod', 'vehicleuke-0.2.3-preview.zip', 'vehicleuke-0.2.4-preview.hmod', 'vehicleuke-0.2.4-preview.zip', 'vehicleuke-0.2.5-preview.hmod', 'vehicleuke-0.2.5-preview.zip', 'vehicleuke-0.2.6-preview.hmod', 'vehicleuke-0.2.6-preview.zip', 'vehicleuke-0.2.7-preview.hmod', 'vehicleuke-0.2.7-preview.zip', 'vehicleuke-0.2.8-preview.hmod', 'vehicleuke-0.2.8-preview.zip', 'vehicleuke-0.2.9-preview.hmod', 'vehicleuke-0.2.9-preview.zip', 'vehicleuke-0.2.10-preview.hmod', 'vehicleuke-0.2.10-preview.zip', 'vehicleuke-0.2.11-preview.hmod', 'vehicleuke-0.2.11-preview.zip', 'vehicleuke-0.2.12-preview.hmod', 'vehicleuke-0.2.12-preview.zip', 'vehicleuke-0.2.13-preview.hmod', 'vehicleuke-0.2.13-preview.zip', 'vehicleuke-0.2.14-preview.hmod', 'vehicleuke-0.2.14-preview.zip', 'vehicleuke-0.2.15-preview.hmod', 'vehicleuke-0.2.15-preview.zip'}
PREFIXES = ('/downloads/', '/files/vehicleuke/', '/native/vehicleuke/target/horizon-mod/')
LIVE_FILES = ('index.html', 'style.css', 'preview.js', 'model.js')


def fingerprint(paths):
    digest = hashlib.sha256()
    for path in sorted(paths):
        if path.is_file():
            stat = path.stat()
            digest.update(f'{path}:{stat.st_mtime_ns}:{stat.st_size}\n'.encode())
            digest.update(hashlib.sha256(path.read_bytes()).digest())
    return digest.hexdigest()


def publish_file(source, destination):
    if destination.is_file() and source.read_bytes() == destination.read_bytes():
        return
    destination.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(dir=destination.parent, prefix='.vehicleuke-live-', delete=False) as output:
        temporary = Path(output.name)
    try:
        shutil.copyfile(source, temporary)
        temporary.chmod((destination if destination.exists() else source).stat().st_mode & 0o777)
        os.replace(temporary, destination)
    finally:
        temporary.unlink(missing_ok=True)


class Studio:
    def __init__(self, root=ROOT, studio=STUDIO, rustc=None):
        self.root = root
        self.studio = studio
        self.rustc = rustc or os.environ.get('RUSTC') or 'rustc'
        self.lock = threading.Lock()
        self.building = False
        self.error = None
        self.watching = True
        self.sources = self.source_revision()
        self.stopped = threading.Event()

    def source_revision(self):
        native = self.root / 'native' / 'vehicleuke'
        paths = [self.root / 'tools' / 'vehicleuke_model_export.rs',
                 self.root / 'tools' / 'vehicleuke_assets.py', native / 'src' / 'model.rs']
        paths.extend((native / 'src' / 'model').rglob('*.rs'))
        paths.extend((native / 'assets' / 'vehicleuke' / 'textures' / 'gui' / 'car').glob('*.png'))
        paths.extend((native / 'assets' / 'vehicleuke' / 'model').glob('*'))
        paths.append(self.studio / 'textures' / 'huracan.png')
        return fingerprint(paths)

    def status(self):
        with self.lock:
            return {'revision': fingerprint(self.studio / name for name in LIVE_FILES),
                    'building': self.building, 'error': self.error, 'watching': self.watching}

    def refresh(self, force=False):
        revision = self.source_revision()
        if revision == self.sources and not force:
            return False
        with self.lock:
            self.building = True
        try:
            with tempfile.TemporaryDirectory(prefix='vehicleuke-live-') as directory:
                temporary = Path(directory)
                binary = temporary / ('vehicleuke-model.exe' if os.name == 'nt' else 'vehicleuke-model')
                commands = [
                    [self.rustc, '--edition=2024', '-O', str(self.root / 'tools' / 'vehicleuke_model_export.rs'), '-o', str(binary)],
                    [str(binary), '--json', str(temporary / 'model.json'), '--obj', str(temporary / 'car.obj'),
                     '--collision', str(temporary / 'collision.obj'), '--mtl', str(temporary / 'car.mtl')],
                    [sys.executable, str(self.root / 'tools' / 'vehicleuke_assets.py'), '--preview',
                     str(temporary / 'model.json'), '--output', str(temporary / 'studio')],
                ]
                for command in commands:
                    subprocess.run(command, cwd=self.root, capture_output=True, text=True, check=True, timeout=90)
                for name in ('car.obj', 'collision.obj', 'car.mtl'):
                    publish_file(temporary / name, self.studio / name)
                generated = temporary / 'studio'
                for texture in sorted((generated / 'textures').glob('*.png')):
                    publish_file(texture, self.studio / 'textures' / texture.name)
                publish_file(generated / 'model.js', self.studio / 'model.js')
            with self.lock:
                self.error = None
            print('VehicleUke live: model regenerated', flush=True)
            return True
        except (OSError, subprocess.SubprocessError) as error:
            message = error.stderr.strip() if isinstance(error, subprocess.CalledProcessError) and error.stderr else str(error)
            with self.lock:
                self.error = message[-2000:]
            print(f'VehicleUke live: {message}', file=sys.stderr, flush=True)
            return False
        finally:
            self.sources = revision
            with self.lock:
                self.building = False

    def watch(self):
        if not (self.studio / 'model.js').is_file():
            self.refresh(force=True)
        while not self.stopped.wait(0.75):
            self.refresh()


class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(STUDIO), **kwargs)

    def do_GET(self):
        if urlsplit(self.path).path == '/__vehicleuke__/status':
            data = json.dumps(self.server.studio.status()).encode()
            self.send_response(200)
            self.send_header('Content-Type', 'application/json; charset=utf-8')
            self.send_header('Content-Length', str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        super().do_GET()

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
    parser.add_argument('--rustc', default=os.environ.get('RUSTC') or 'rustc')
    parser.add_argument('--no-watch', action='store_true', help='serve without regenerating when model sources change')
    args = parser.parse_args()
    subprocess.run(
        [sys.executable, str(ROOT / 'tools' / 'vehicleuke_package.py'), '--output', str(DOWNLOADS)],
        check=True,
    )
    studio = Studio(rustc=args.rustc)
    studio.watching = not args.no_watch
    with ThreadingHTTPServer((args.host, args.port), Handler) as server:
        server.studio = studio
        watcher = None
        if not args.no_watch:
            watcher = threading.Thread(target=studio.watch, daemon=True)
            watcher.start()
        print(f'VehicleUke studio: http://{args.host}:{args.port}/', flush=True)
        try:
            server.serve_forever()
        finally:
            studio.stopped.set()
            if watcher:
                watcher.join(timeout=2)


if __name__ == '__main__':
    main()
