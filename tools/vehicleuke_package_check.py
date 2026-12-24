#!/usr/bin/env python3
"""Validate VehicleUke's native archive, optionally with Horizon's exact package reader."""
import argparse
import json
import os
import shutil
import subprocess
import tempfile
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile

from vehicleuke_package import validate_native_archive

ROOT = Path(__file__).resolve().parents[1]
CHECKER = ROOT / 'tools/vehicleuke_package_check.rs'


def exact(horizon, package):
    horizon = horizon.resolve()
    if not (horizon / 'crates/horizon-mod-package/Cargo.toml').is_file():
        raise SystemExit(f'Not a Horizon source checkout: {horizon}')
    with tempfile.TemporaryDirectory(prefix='vehicleuke-package-check-') as temporary:
        root = Path(temporary)
        project = root / 'checker'
        (project / 'src').mkdir(parents=True)
        shutil.copyfile(CHECKER, project / 'src/main.rs')
        dependency = horizon / 'crates/horizon-mod-package'
        (project / 'Cargo.toml').write_text(
            '[package]\nname = "vehicleuke-package-check"\nversion = "0.0.0"\nedition = "2024"\n'
            f'\n[dependencies]\nhorizon-mod-package = {{ path = {json.dumps(str(dependency))} }}\n'
        )
        subprocess.run(['cargo', 'build', '--quiet', '--manifest-path', str(project / 'Cargo.toml')], check=True)
        binary = project / 'target/debug' / ('vehicleuke-package-check.exe' if os.name == 'nt' else 'vehicleuke-package-check')
        subprocess.run([str(binary), str(package.resolve())], check=True)

        broken = root / 'broken.hmod'
        with ZipFile(package) as source, ZipFile(broken, 'w', compression=ZIP_DEFLATED) as output:
            for entry in source.infolist():
                output.writestr(entry, source.read(entry.filename))
            output.writestr('RELEASE_NOTES.md', 'release notes must not enter the native archive')
        result = subprocess.run([str(binary), str(broken)], capture_output=True, text=True)
        if result.returncode == 0 or 'unexpected package path: RELEASE_NOTES.md' not in result.stderr:
            raise SystemExit(f'Horizon did not reproduce the RELEASE_NOTES.md regression: {result.stdout}{result.stderr}')
        print('Horizon rejects RELEASE_NOTES.md; the repaired archive is accepted')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('package', type=Path)
    parser.add_argument('--horizon', type=Path, help='Exact Horizon checkout for its package reader')
    args = parser.parse_args()
    validate_native_archive(args.package)
    print(f'{args.package}: native package paths accepted')
    if args.horizon:
        exact(args.horizon, args.package)
