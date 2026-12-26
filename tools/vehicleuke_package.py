#!/usr/bin/env python3
"""Build deterministic VehicleUke .hmod and offline preview archives."""
import argparse
import hashlib
import re
import stat
import struct
import tomllib
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'native/vehicleuke'
PREVIEW = ROOT / 'docs/vehicleuke'
VERSION = tomllib.loads((NATIVE / 'horizon-mod.toml').read_text())['version']
NOT_PACKAGED = {'.git', 'target', '.horizon'}
NOTICE_PREFIXES = ('README', 'LICENSE', 'LICENCE', 'COPYING', 'NOTICE')
NATIVE_METADATA = {'horizon-mod.toml', 'layouts.json', 'uses.json', 'icon.png'}


def source_file(name):
    if any(part in NOT_PACKAGED for part in name.split('/')):
        return False
    return (name in {'Cargo.toml', 'Cargo.lock', 'build.rs'}
            or (name.startswith('src/') and name.endswith(('.rs', '.toml')))
            or ('/' not in name and name.startswith(NOTICE_PREFIXES)))


def plain_path(name):
    if not name.isascii() or name.startswith('/') or '\\' in name or ':' in name:
        return False
    for part in name.split('/'):
        if not part or part in {'.', '..'} or part.endswith(('.', ' ')) or '~' in part or len(part) > 255:
            return False
        stem = part.split('.')[0].rstrip(' ').lower()
        if stem in {'con', 'prn', 'aux', 'nul'} or re.fullmatch(r'(com|lpt)[1-9¹²³]', stem):
            return False
    return True


def native_path(name):
    return (name in NATIVE_METADATA or name.startswith(('assets/', 'data/'))
            or source_file(name))


def validate_native_entries(entries):
    seen = set()
    for name, mode in entries:
        path = name.removesuffix('/')
        if not plain_path(path) or path.lower() in seen:
            raise ValueError(f'invalid or duplicate package path: {name}')
        seen.add(path.lower())
        if name.endswith('/'):
            if stat.S_IFMT(mode) not in (0, stat.S_IFDIR):
                raise ValueError(f'unsupported package path type: {name}')
        else:
            if stat.S_IFMT(mode) not in (0, stat.S_IFREG) or mode & 0o111:
                raise ValueError(f'unsupported package path type: {name}')
            if not native_path(name):
                raise ValueError(f'unexpected package path: {name}')


def validate_native_archive(path):
    with ZipFile(path) as archive:
        assert archive.testzip() is None
        validate_native_entries((entry.filename, entry.external_attr >> 16) for entry in archive.infolist())
        assert 'horizon-mod.toml' in archive.namelist()
        assert 'Cargo.toml' in archive.namelist()
        assert 'src/lib.rs' in archive.namelist()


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
    assert len(manifest['native']['mixin']) == 22
    assert all((NATIVE / row['helper']).is_file() for row in manifest['native']['mixin'])
    modules = manifest['native']['module']
    assert len(modules) == 1 and modules[0]['id'] == 'car-roles'
    assert all((NATIVE / row['source']).is_file() for row in modules)
    # Release notes are GitHub metadata, not an allowed native package path.
    sources = [NATIVE/'horizon-mod.toml', NATIVE/'Cargo.toml', NATIVE/'README.md']
    sources += sorted((NATIVE/'src').rglob('*.rs'))
    import json
    gui = sorted((NATIVE/'assets/vehicleuke/textures/gui/car').glob('*.png'))
    assert len(gui) == 11
    for sprite in gui:
        raw = sprite.read_bytes()
        assert raw.startswith(b'\x89PNG\r\n\x1a\n') and len(raw) <= 256*1024
        assert struct.unpack('>II',raw[16:24]) in [(16,16),(32,16),(32,32)]
    sprites = sorted((NATIVE/'assets/vehicleuke/textures/gui/model').glob('*.png'))
    catalog = json.loads((ROOT/'tools/vehicleuke_car_catalog.json').read_text())
    assert catalog['car_count'] == len(catalog['cars']) == 25
    reference = sorted((NATIVE/'assets/vehicleuke/model').glob('*'))
    expected = {f"{car['slug']}.{suffix}" for car in catalog['cars'] for suffix in ('mesh', 'rgba')}
    assert {path.name for path in reference} == expected
    for path in reference:
        if path.suffix == '.rgba':
            assert path.stat().st_size == 512 * 512 * 4, path
        else:
            assert path.stat().st_size < 10_000_000, path
    assert (NATIVE/'assets/vehicleuke/model/huracan.mesh').stat().st_size < 3_000_000
    assert sum(path.stat().st_size for path in reference) < 100_000_000
    sources += reference
    sources += [NATIVE/'LICENSE-REFERENCE.md']
    models = sorted((NATIVE/'assets/vehicleuke/models/car').glob('*/*.json'))
    assert len(models) == (24 * 5 + 8) * 4
    used = set()
    for model in models:
        document = json.loads(model.read_text())
        assert document['loader'] == 'vehicleuke:mesh', model
        assert document['render_type'] in ('minecraft:cutout', 'minecraft:translucent'), model
        assert document['textures'], model
        for value in document['textures'].values():
            assert value.startswith('vehicleuke:gui/model/'), (model, value)
            used.add(value.removeprefix('vehicleuke:gui/model/') + '.png')
    assert {sprite.name for sprite in sprites} == used
    for sprite in sprites:
        raw = sprite.read_bytes()
        assert raw.startswith(b'\x89PNG\r\n\x1a\n') and len(raw) <= 256*1024, sprite
        width, height = struct.unpack('>II', raw[16:24])
        assert width == height and width in (8, 16, 32, 64, 128), (sprite, width, height)
    sources += gui + sprites
    resources = sorted((NATIVE/'assets').rglob('*.json'))
    assert len(resources) == 2 + len(models)
    sources += resources
    name = f"vehicleuke-{manifest['version']}-preview.hmod"
    entries = [(source.relative_to(NATIVE).as_posix(),source) for source in sources]
    validate_native_entries((name, 0o100644) for name, _ in entries)
    digest = archive(output/name, entries)
    validate_native_archive(output/name)
    print(f'{name}: {digest}')
    return output/name


def preview(output):
    required = ['index.html','style.css','preview.js','model.js','car.obj','car.mtl','collision.obj','README.md','LICENSE-REFERENCE.md']
    assert all((PREVIEW/name).is_file() for name in required)
    sources = [(name,PREVIEW/name) for name in required]
    sources += [(f'textures/{path.name}',path) for path in sorted((PREVIEW/'textures').glob('*.png'))]
    assert len(sources) == len(required)+12
    assert (PREVIEW/'textures/huracan.png').is_file()
    name = f'vehicleuke-{VERSION}-preview.zip'
    digest = archive(output/name,sources)
    print(f'{name}: {digest}')
    return output/name


if __name__ == '__main__':
    parser = argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,default=NATIVE/'target/horizon-mod')
    parser.add_argument('--preview-only',action='store_true')
    parser.add_argument('--check',type=Path,help='Validate an existing native .hmod without rebuilding')
    args=parser.parse_args()
    if args.check:
        validate_native_archive(args.check)
        print(f'{args.check}: native package paths accepted')
    else:
        if not args.preview_only: package(args.output)
        preview(args.output)
