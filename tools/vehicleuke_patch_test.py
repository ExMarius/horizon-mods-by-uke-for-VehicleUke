#!/usr/bin/env python3
"""Plan and apply every VehicleUke mixin with Horizon's exact patch generator and mixins tool."""
import argparse
import json
import os
import shutil
import subprocess
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'native/vehicleuke'
GENERATOR = ROOT / 'tools/vehicleuke_patch_generator.rs'


def run(command, cwd=None):
    print('+ ' + ' '.join(map(str, command)), flush=True)
    subprocess.run(list(map(str, command)), cwd=cwd, check=True)


def reset(path):
    if path.is_dir():
        shutil.rmtree(path)
    elif path.exists():
        path.unlink()


def check(args):
    manifest = tomllib.loads((NATIVE / 'horizon-mod.toml').read_text())
    horizon = args.horizon.resolve()
    revision = manifest['native']['horizon']
    if not (horizon / 'crates/horizon-client/src/game/network/remote/mod.rs').is_file():
        raise SystemExit(f'Not a Horizon source checkout: {horizon}')
    if not args.mixins and not args.tool:
        raise SystemExit('Pass --mixins <exact horizon-mixins checkout> or --tool <horizon-mixins binary>')
    with tempfile.TemporaryDirectory(prefix='vehicleuke-patch-') as temporary:
        out = args.out.resolve() if args.out else Path(temporary) / 'output'
        out.mkdir(parents=True, exist_ok=True)
        for name in ('patch-workspace', 'patch-mods', 'patch-applied', 'plan.json'):
            reset(out / name)
        generator = Path(temporary) / 'generator'
        (generator / 'src').mkdir(parents=True)
        shutil.copyfile(GENERATOR, generator / 'src/main.rs')
        api = horizon / 'crates/horizon-mod-api-gen'
        surface = horizon / 'crates/horizon-mod-surface'
        (generator / 'Cargo.toml').write_text(
            '[package]\nname = "vehicleuke-patch-generator"\nversion = "0.0.0"\nedition = "2024"\n'
            f'\n[dependencies]\nhorizon-mod-api-gen = {{ path = {json.dumps(str(api))} }}\n'
            f'horizon-mod-surface = {{ path = {json.dumps(str(surface))} }}\n'
            'proc-macro2 = "1"\ntoml = "1.1"\n'
        )
        command = ['cargo', 'run', '--quiet', '--manifest-path', generator / 'Cargo.toml', '--',
                   horizon, NATIVE, out]
        if args.index:
            command.append(args.index.resolve())
        run(command)
        if args.tool:
            tool = args.tool.resolve()
        else:
            mixins = args.mixins.resolve()
            if not (mixins / 'crates/horizon-mixins-cli/Cargo.toml').is_file():
                raise SystemExit(f'Not a horizon-mixins checkout: {mixins}')
            target = out / 'mixins-target'
            run(['cargo', 'build', '--locked', '--manifest-path', mixins / 'Cargo.toml',
                 '--target-dir', target, '-p', 'horizon-mixins-cli'])
            tool = target / 'debug' / ('horizon-mixins.exe' if os.name == 'nt' else 'horizon-mixins')
        workspace = out / 'patch-workspace'
        mods = out / 'patch-mods'
        plan = out / 'plan.json'
        run([tool, 'plan', '--workspace', workspace, '--mods', mods, '--out', plan])
        data = json.loads(plan.read_text())
        rows = manifest['native']['mixin']
        assert len(data['injections']) == len(rows), data
        rider = next(row for row in data['injections'] if row['injection_id'] == 'car-remote-rider')
        assert rider['kind'] == 'RETURN', rider
        assert rider.get('captures', []) == [] and rider['contract'].get('result') is None, rider
        assert rider['contract']['value'].replace(' ', '') == '()', rider
        assert rider['target'].endswith('::position_riders'), rider
        light = next(row for row in data['injections'] if row['injection_id'] == 'car-render-light')
        assert light['kind'] == 'MODIFY_ARG' and light['argument'] == 5, light
        assert light['selector'] == 'self.mod_entity_renderer_geometry', light
        assert {capture['binding'] for capture in light.get('captures', [])} == {'entity', 'block'}, light
        assert (workspace / '.horizon-revision').read_text() == revision
        source = (workspace / 'horizon_patched/src/lib.rs').read_text()
        assert 'mod vehicleuke_roles' in source and 'fn driver' in source, 'car-roles module was not emitted'
        assert 'fn car_guest_leave' not in source, 'helper leaked before horizon-mixins apply'
        applied = out / 'patch-applied'
        run([tool, 'apply', '--workspace', workspace, '--mods', mods, '--out', applied])
        source = (applied / 'horizon_patched/src/lib.rs').read_text()
        assert 'fn remote_rider' in source and 'remote_rider(' in source, 'remote-rider helper was not emitted'
        assert 'self.tick_remote_entities_body(running)' in source, 'stock entity tick was not preserved'
        assert 'fn remote_rider' in source and 'previous_point' in source, 'passenger correction was not emitted'
        assert 'fn car_light' in source and 'car_light(' in source, 'car lighting helper was not emitted'
        assert 'mod vehicleuke_roles' in source and 'fn car_guest_leave' in source, 'car roles or guest leave helper was not emitted'
        print(f'PASS: {len(rows)} mixins planned and applied with horizon-mixins {manifest["native"]["mixins"]}', flush=True)


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--horizon', type=Path, required=True, help='exact Horizon source checkout')
    parser.add_argument('--mixins', type=Path, help='exact horizon-mixins source checkout to build')
    parser.add_argument('--tool', type=Path, help='already built horizon-mixins binary')
    parser.add_argument('--out', type=Path, help='keep generated workspace, plan and applied source here')
    parser.add_argument('--index', type=Path, help='optional published functions.json for the exact build')
    check(parser.parse_args())
