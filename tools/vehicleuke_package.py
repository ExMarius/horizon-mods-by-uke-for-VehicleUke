#!/usr/bin/env python3
"""Build deterministic VehicleUke .hmod and offline preview archives."""
import argparse
import hashlib
import struct
import tomllib
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'native/vehicleuke'
PREVIEW = ROOT / 'docs/vehicleuke'
VERSION = tomllib.loads((NATIVE / 'horizon-mod.toml').read_text())['version']


def archive(path, entries):
    path.parent.mkdir(parents=True, exist_ok=True)
    with ZipFile(path, 'w', compression=ZIP_DEFLATED, compresslevel=9) as output:
        for name, source in sorted(entries, key=lambda row: row[0]):
            info = ZipInfo(name, (1980, 1, 1, 0, 0, 0))
            info.create_system = 3
            info.external_attr = 0o100644 << 16
            output.writestr(info, source.read_bytes(), compress_type=ZIP_DEFLATED, compresslevel=9)
    with ZipFile(path) as output:
        assert output.testzip() is None
        assert len(output.namelist()) == len(entries)
    return hashlib.sha256(path.read_bytes()).hexdigest()


def package(output):
    manifest = tomllib.loads((NATIVE / 'horizon-mod.toml').read_text())
    cargo = tomllib.loads((NATIVE / 'Cargo.toml').read_text())
    assert manifest['version'] == cargo['package']['version'] == VERSION
    assert manifest['native']['game'] == '26.4.1'
    assert manifest['native']['horizon'] == 'ee172b7b26ebc080a62d0914363e5e3c4de68c84'
    assert manifest['native']['mixins'] == '4b21053b491513f3991272cca1898e39889de06c'
    assert len(manifest['native']['mixin']) == 16
    assert all((NATIVE / row['helper']).is_file() for row in manifest['native']['mixin'])
    sources = [NATIVE/'horizon-mod.toml', NATIVE/'Cargo.toml', NATIVE/'README.md', NATIVE/'RELEASE_NOTES.md']
    sources += sorted((NATIVE/'src').rglob('*.rs'))
    sprites = sorted((NATIVE/'assets').rglob('*.png'))
    assert len(sprites) == 12
    assert len(list((NATIVE/'assets/vehicleuke/textures/gui/car').glob('*.png'))) == 11
    for sprite in sprites:
        raw = sprite.read_bytes()
        assert raw.startswith(b'\x89PNG\r\n\x1a\n') and len(raw) <= 256*1024
        assert struct.unpack('>II',raw[16:24]) in [(16,16),(32,16),(32,32)]
    sources += sprites
    resources = sorted((NATIVE/'assets').rglob('*.json'))
    assert len(resources) == 2
    sources += resources
    name = f"vehicleuke-{manifest['version']}-preview.hmod"
    digest = archive(output/name, [(source.relative_to(NATIVE).as_posix(),source) for source in sources])
    print(f'{name}: {digest}')
    return output/name


def preview(output):
    required = ['index.html','style.css','preview.js','model.js','car.obj','car.mtl','collision.obj','README.md']
    assert all((PREVIEW/name).is_file() for name in required)
    sources = [(name,PREVIEW/name) for name in required]
    sources += [(f'textures/{path.name}',path) for path in sorted((PREVIEW/'textures').glob('*.png'))]
    assert len(sources) == len(required)+11
    name = f'vehicleuke-{VERSION}-preview.zip'
    digest = archive(output/name,sources)
    print(f'{name}: {digest}')
    return output/name


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=NATIVE/'target/horizon-mod')
    parser.add_argument('--preview-only',action='store_true')
    args=parser.parse_args()
    if not args.preview_only: package(args.output)
    preview(args.output)
