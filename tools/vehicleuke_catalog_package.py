#!/usr/bin/env python3
"""Validate and install the generated VehicleUke VUCA car catalog.

The source GLBs stay in the survey/cache directory. Only the compact mesh and
raw atlas files needed by the native mod are written into the repository.
"""
import argparse
import hashlib
import json
import math
import shutil
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'native/vehicleuke'
DOCS = ROOT / 'docs/vehicleuke'
MANIFEST = ROOT / 'tools/vehicleuke_car_catalog.json'
ATLAS_SIZE = 512


def rust_string(value):
    out = ['"']
    for char in str(value):
        code = ord(char)
        if char == '\\':
            out.append('\\\\')
        elif char == '"':
            out.append('\\"')
        elif char == '\n':
            out.append('\\n')
        elif char == '\r':
            out.append('\\r')
        elif char == '\t':
            out.append('\\t')
        elif code < 32 or code == 127:
            out.append(f'\\u{{{code:x}}}')
        else:
            out.append(char)
    out.append('"')
    return ''.join(out)


def rust_comment(value):
    return str(value).replace('\n', ' ').replace('\r', ' ')


def u16(data, at):
    return struct.unpack_from('<H', data, at)[0]


def u32(data, at):
    return struct.unpack_from('<I', data, at)[0]


def validate_mesh(path, report):
    data = path.read_bytes()
    assert len(data) >= 9 and data[:4] == b'VUCA', path
    assert u16(data, 4) == 2, path
    materials = report['materials']
    assert u16(data, 6) == len(materials), path
    wheel_count = data[8]
    assert wheel_count in (0, 4), (path, 'wheel count')
    # Version 2 stores a wheel pivot table before the material records.
    wheels = {}
    at = 9
    for _ in range(wheel_count):
        assert at + 17 <= len(data), (path, 'wheel table')
        group = data[at]
        center = struct.unpack_from('<fff', data, at + 1)
        radius = struct.unpack_from('<f', data, at + 13)[0]
        at += 17
        assert 1 <= group <= 4 and group not in wheels, (path, 'wheel group')
        assert all(abs(value) < 10 and value == value for value in center), (path, 'wheel center')
        assert 0 < radius < 1, (path, 'wheel radius')
        wheels[group] = center
    centers = report['wheelCenters']
    if centers:
        assert wheel_count == 4, (path, 'missing wheels')
        for index, center in enumerate(centers):
            group = index + 1
            assert group in wheels, (path, 'missing wheel group')
            assert all(abs(a - b) < 1e-4 for a, b in zip(wheels[group], center)), (path, 'wheel center')
    else:
        assert not wheel_count, (path, 'unexpected wheels')
    at += len(materials) * 48
    assert at <= len(data), (path, 'material records')
    chunks = 0
    triangles = 0
    groups = set()
    while at < len(data):
        assert at + 15 <= len(data), (path, 'chunk header')
        group = data[at]
        material = u16(data, at + 1)
        vertices = u32(data, at + 3)
        count = u32(data, at + 7)
        at += 15
        assert group == 0 or group in wheels, (path, 'unpivoted wheel group')
        groups.add(group)
        assert material < len(materials), (path, 'material')
        assert vertices and count, (path, 'empty chunk')
        assert at + vertices * 13 + count * 12 <= len(data), (path, 'chunk size')
        at += vertices * 13
        for _ in range(count * 3):
            assert u32(data, at) < vertices, (path, 'index')
            at += 4
        chunks += 1
        triangles += count
    assert at == len(data), (path, 'trailing bytes')
    assert chunks == report['chunks'], (path, 'chunk count')
    assert chunks == len(report['chunksDetail']), (path, 'chunk detail')
    assert triangles == report['outputTriangles'], (path, 'triangle count')
    assert groups == ({0} | set(wheels)), (path, 'empty wheel group')
    assert report['rotationY'] == report['car'].get('rotation_y'), (path, 'rotation')
    assert report['sha'] == report['car']['source_sha256'], (path, 'source hash')
    validate_tiles(path.parent, report['car']['slug'], materials)
    return len(data), triangles


def png_size(path):
    raw = path.read_bytes()
    assert raw.startswith(b'\x89PNG\r\n\x1a\n'), path
    width, height = struct.unpack('>II', raw[16:24])
    assert raw[24] == 8 and raw[25] == 6, (path, 'RGBA PNG')
    return width, height


def validate_tiles(directory, slug, materials):
    for index, material in enumerate(materials):
        tile = material.get('tile')
        assert tile, (slug, index, 'tile')
        x, y, w, h, side = tile['x'], tile['y'], tile['w'], tile['h'], tile['side']
        assert all(isinstance(v, int) for v in (x, y, w, h, side)), (slug, index, 'tile ints')
        assert x >= 0 and y >= 0 and w > 0 and h > 0 and x + w <= ATLAS_SIZE and y + h <= ATLAS_SIZE, (slug, index, 'tile bounds')
        assert side in (8, 16, 32, 64, 128) and side >= max(w, h) and side < 2 * max(w, h), (slug, index, 'tile side')
        png = directory / f'{slug}-m{index}.png'
        assert png.is_file(), png
        assert png_size(png) == (side, side), png
        assert png.stat().st_size <= 256 * 1024, png


def validate_manifest(manifest):
    assert manifest['format'] == 1
    assert manifest['car_count'] == len(manifest['cars']) == 25
    assert [car['id'] for car in manifest['cars']] == list(range(25))
    assert len({car['slug'] for car in manifest['cars']}) == 25
    for car in manifest['cars']:
        for key in ('slug', 'name', 'source', 'source_sha256', 'source_bytes',
                    'source_git_blob_sha1', 'author', 'sketchfab', 'license',
                    'license_url', 'license_record', 'license_text'):
            assert car.get(key), (car['id'], key)
        assert car['license'] == 'CC BY 4.0'
        assert len(car['source_sha256']) == 64
        assert len(car['source_git_blob_sha1']) == 40
        if car['id']:
            assert isinstance(car.get('rotation_y'), (int, float)), car['slug']


def generate_rust(manifest, reports, output_root):
    lines = [
        '// Generated by tools/vehicleuke_catalog_package.py; do not edit by hand.',
        'use super::reference::ReferenceMaterial;',
        'use super::CatalogCar;',
        'use std::sync::LazyLock;',
        '',
    ]
    for car in manifest['cars'][1:]:
        report = reports[car['id']]
        ident = f"CAR_{car['id']}"
        lines.append(f"static {ident}_MATERIALS: &[ReferenceMaterial] = &[")
        for material in report['materials']:
            assert 'doubleSided' in material, (car['slug'], material['name'])
            fallback = int(material['fallback'])
            assert 0 <= fallback <= 0xFFFFFF
            alpha = int(material['alpha']) / 255.0
            shine = float(material['shine'])
            lines.extend([
                '    ReferenceMaterial {',
                f"        name: {rust_string(material['name'])},",
                f"        fallback: 0x{fallback:06X},",
                f"        emissive: {str(bool(material['emissive'])).lower()},",
                f"        translucent: {str(bool(material['translucent'])).lower()},",
                f"        cutout: {str(bool(material['cutout'])).lower()},",
                f"        alpha: {alpha:.3f},",
                f"        shine: {shine:.2f},",
                f"        tile: [{material['tile']['x']}, {material['tile']['y']}, {material['tile']['side']}],",
                f"    }}, // {rust_comment(material['name'])}",
            ])
        lines.append('];')
        values = [str(bool(material['doubleSided'])).lower() for material in report['materials']]
        single_line = f"static {ident}_DOUBLE_SIDED: &[bool] = &[{', '.join(values)}];"
        if len(single_line) <= 100:
            lines.append(single_line)
            lines.append('')
            continue
        lines.append(f"static {ident}_DOUBLE_SIDED: &[bool] = &[")
        # Match rustfmt's 100-column array packing (four-space indent).
        row = []
        row_width = 4
        for material in report['materials']:
            value = str(bool(material['doubleSided'])).lower()
            added = len(value) + (2 if row else 0)
            if row and row_width + added + 1 > 100:
                lines.append('    ' + ', '.join(row) + ',')
                row = []
                row_width = 4
                added = len(value)
            row.append(value)
            row_width += added
        if row:
            lines.append('    ' + ', '.join(row) + ',')
        lines.extend(['];', ''])

    lines.append('pub static CARS: [CatalogCar; 25] = [')
    for car in manifest['cars']:
        ident = car['id']
        slug = car['slug']
        if ident == 0:
            lines.extend([
                '    CatalogCar {',
                '        id: 0,',
                f'        slug: {rust_string(slug)},',
                f'        name: {rust_string(car["name"])},',
                '        atlas: super::reference::ATLAS,',
                '        mesh: &[],',
                '        materials: &[],',
                '        double_sided: &[],',
                '        model: LazyLock::new(super::reference::build),',
                '    },',
            ])
            continue
        report = reports[ident]
        mesh = output_root / slug / f'{slug}.mesh'
        atlas = output_root / slug / f'{slug}.rgba'
        # The include path is relative to src/model/catalog_data.rs.
        mesh_include = f'../../assets/vehicleuke/model/{slug}.mesh'
        atlas_include = f'../../assets/vehicleuke/model/{slug}.rgba'
        lines.extend([
            '    CatalogCar {',
            f'        id: {ident},',
            f'        slug: {rust_string(slug)},',
            f'        name: {rust_string(car["name"])},',
            f'        atlas: include_bytes!({rust_string(atlas_include)}),',
            f'        mesh: include_bytes!({rust_string(mesh_include)}),',
            f'        materials: CAR_{ident}_MATERIALS,',
            f'        double_sided: CAR_{ident}_DOUBLE_SIDED,',
            '        model: LazyLock::new(|| {',
            '            super::build_catalog(',
            f'                {ident},',
            f'                include_bytes!({rust_string(mesh_include)}),',
            f'                include_bytes!({rust_string(atlas_include)}),',
            f'                CAR_{ident}_MATERIALS,',
            f'                CAR_{ident}_DOUBLE_SIDED,',
            '            )',
            '        }),',
            '    },',
        ])
        assert mesh.is_file() and atlas.is_file()
    lines.extend(['];', ''])
    (NATIVE / 'src/model/catalog_data.rs').write_text('\n'.join(lines))


def generate_licenses(manifest):
    lines = [
        '# Atribuire — modele 3D',
        '',
        'Catalogul VehicleUke conține 25 de modele. Geometriile și texturile importate',
        'sunt distribuite sub Creative Commons Attribution 4.0 International (CC BY 4.0);',
        'codul VehicleUke rămâne licențiat MIT. Fiecare model are propriul autor și',
        'propria înregistrare de licență, păstrate mai jos.',
        '',
        'Modificări comune: decodare Draco, conversie de coordonate, normalizare la',
        'lungimea de 5.16 blocuri, simplificare a geometriei, atlas de texturi de',
        '512×512 și adaptarea transparenței. Huracán păstrează geometria, interiorul,',
        'pozițiile scaunelor și comportarea avatarului din versiunile anterioare.',
        '',
    ]
    for car in manifest['cars']:
        lines.extend([
            f"## {car['id']}. {car['name']}",
            '',
            f"- Autor: {car['author']}",
            f"- Referință: {car['sketchfab']}",
            f"- Licență: {car['license']} — {car['license_url']}",
            f"- GLB: {car['source']}",
            f"- SHA-256 al GLB original: `{car['source_sha256']}`.",
            f"- Înregistrare de licență: {car['license_record']}",
            '',
            'Textul înregistrării sursă:',
            '',
        ])
        lines.extend(f'> {line}' if line else '>' for line in car['license_text'].splitlines())
        lines.append('')
    lines.extend([
        'Lamborghini, Huracán, Ferrari, BMW, McLaren și celelalte mărci sunt mărci ale',
        'deținătorilor lor; proiectul nu este afiliat sau aprobat de acestea.',
        '',
        'Textul legal al licenței este disponibil la https://creativecommons.org/licenses/by/4.0/legalcode.',
        '',
    ])
    text = '\n'.join(lines)
    (NATIVE / 'LICENSE-REFERENCE.md').write_text(text)
    (DOCS / 'LICENSE-REFERENCE.md').write_text(text)


PIECES = ('body', 'wheel0', 'wheel1', 'wheel2', 'wheel3')
PASSES = (('', 'minecraft:cutout'), ('-glass', 'minecraft:translucent'),
          ('-glow', 'minecraft:cutout'), ('-glowglass', 'minecraft:translucent'))


def install(manifest, reports, output_root):
    destination = NATIVE / 'assets/vehicleuke/model'
    destination.mkdir(parents=True, exist_ok=True)
    sprites = NATIVE / 'assets/vehicleuke/textures/gui/model'
    sprites.mkdir(parents=True, exist_ok=True)
    for car in manifest['cars'][1:]:
        slug = car['slug']
        for suffix in ('mesh', 'rgba'):
            source = output_root / slug / f'{slug}.{suffix}'
            shutil.copyfile(source, destination / f'{slug}.{suffix}')
        report = reports[car['id']]
        textures = {}
        for index in range(len(report['materials'])):
            shutil.copyfile(output_root / slug / f'{slug}-m{index}.png', sprites / f'{slug}_m{index}.png')
            textures[f'm{index}'] = f'vehicleuke:gui/model/{slug}_m{index}'
        models = NATIVE / 'assets/vehicleuke/models/car' / slug
        models.mkdir(parents=True, exist_ok=True)
        for piece in PIECES:
            for suffix, render_type in PASSES:
                document = {'loader': 'vehicleuke:mesh', 'render_type': render_type, 'textures': textures}
                (models / f'{piece}{suffix}.json').write_text(json.dumps(document, indent=1) + '\n')
    generate_rust(manifest, reports, output_root)
    generate_licenses(manifest)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output-root', type=Path, default=Path('/tmp/vehicleuke-catalog-final'))
    parser.add_argument('--check', action='store_true', help='validate without writing repository files')
    args = parser.parse_args()
    manifest = json.loads(MANIFEST.read_text())
    validate_manifest(manifest)
    reports = {}
    total_mesh = total_atlas = total_triangles = 0
    for car in manifest['cars'][1:]:
        slug = car['slug']
        directory = args.output_root / slug
        report_path = directory / f'{slug}.json'
        report = json.loads(report_path.read_text())
        assert report['car']['id'] == car['id'] and report['car']['slug'] == slug
        mesh_path = directory / f'{slug}.mesh'
        atlas_path = directory / f'{slug}.rgba'
        mesh_bytes, triangles = validate_mesh(mesh_path, report)
        atlas_bytes = atlas_path.stat().st_size
        assert atlas_bytes == ATLAS_SIZE * ATLAS_SIZE * 4, atlas_path
        total_mesh += mesh_bytes
        total_atlas += atlas_bytes
        total_triangles += triangles
        reports[car['id']] = report
        print(f'{car["id"]:2} {slug:28} {triangles:7} triangles  {mesh_bytes:8} mesh bytes')
    assert len(reports) == 24
    print(f'Validated 24 generic cars: {total_triangles} triangles, '
          f'{total_mesh + total_atlas} bytes mesh+atlas')
    if not args.check:
        install(manifest, reports, args.output_root)
        print('Installed catalog assets, Rust tables and license attributions.')


if __name__ == '__main__':
    main()
