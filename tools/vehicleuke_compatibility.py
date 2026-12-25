#!/usr/bin/env python3
"""Check VehicleUke's native targets against an exact Horizon source checkout."""
import argparse
import re
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
NATIVE = ROOT / 'native/vehicleuke'
TARGET_FILES = {
    'native_entity_moves': 'modding/native_entity_moves.rs',
    'native_entity_renderers': 'modding/native_entity_renderers.rs',
    'remote_vehicles': 'network/remote_vehicles.rs',
    'lan_vehicles': 'network/lan_vehicles.rs',
    'lan_entities': 'network/lan_entities.rs',
    'lan_actions::turns': 'network/lan_actions/turns.rs',
    'remote::general': 'network/remote/general.rs',
    'general': 'entities/general.rs',
    'entity_type_rows': 'modding/entity_type_rows.rs',
    'passengers': 'entities/passengers.rs',
    'seats': 'entities/seats.rs',
    'remote': 'network/remote/mod.rs',
    'remote::entities': 'network/remote/entities.rs',
    'remote::tick_entities': 'network/remote/tick_entities.rs',
}


def require(condition, message):
    if not condition:
        raise SystemExit(message)


def block(text, start):
    """Read a balanced Rust block, ignoring braces inside comments and strings."""
    depth = 0
    index = start
    mode = 'code'
    while index < len(text):
        char = text[index]
        pair = text[index:index + 2]
        if mode == 'line':
            if char == '\n':
                mode = 'code'
        elif mode == 'comment':
            if pair == '*/':
                mode = 'code'
                index += 1
        elif mode == 'string':
            if char == '\\':
                index += 1
            elif char == '"':
                mode = 'code'
        elif pair == '//':
            mode = 'line'
            index += 1
        elif pair == '/*':
            mode = 'comment'
            index += 1
        elif char == '"':
            mode = 'string'
        elif char == '{':
            depth += 1
        elif char == '}':
            depth -= 1
            if depth == 0:
                return text[start:index + 1]
        index += 1
    raise SystemExit('Unbalanced Rust block')


def function(text, name):
    match = re.search(r'\bfn\s+' + re.escape(name) + r'\s*\(', text)
    require(match, f'Missing target function: {name}')
    opening = text.find('{', match.end())
    require(opening != -1, f'Missing target body: {name}')
    return text[match.start():opening], block(text, opening)


def check(horizon):
    manifest = tomllib.loads((NATIVE / 'horizon-mod.toml').read_text())
    native = manifest['native']
    require(re.fullmatch('[0-9a-f]{40}', native['horizon']), 'Invalid Horizon revision')
    version = (horizon / 'crates/horizon-core/src/version.rs').read_text()
    require(re.search(r'VERSION_ID: &str = "' + re.escape(native['game']) + '"', version),
            f'Horizon source is not for game {native["game"]}')
    mixins = (horizon / 'crates/horizon-mod-package/src/mixins_tool.rs').read_text()
    require(re.search(r'REV: &str = "' + re.escape(native['mixins']) + '"', mixins),
            'Horizon source uses another horizon-mixins revision')
    game = horizon / 'crates/horizon-client/src/game'
    targets = {}
    for row in native['mixin']:
        target = row['target'].removeprefix('horizon_client::game::')
        module, name = target.rsplit('::', 1)
        module = module.split('::Game', 1)[0].split('::<', 1)[0].split('::EntityTypeRows', 1)[0].split('::GeneralRow', 1)[0]
        require(module in TARGET_FILES, f'Unknown target module: {module}')
        signature, body = function((game / TARGET_FILES[module]).read_text(), name)
        targets[row['id']] = (signature, body)
        for binding in row.get('bindings', []):
            value = binding['value']
            if re.fullmatch(r'[a-z_]+', value) and value not in {'self', 'game', 'row'}:
                require(re.search(r'\b' + re.escape(value) + r'\b', signature),
                        f'{row["id"]}: binding {value} is not in the target signature')
        if row.get('selector'):
            selector = row['selector']
            require(body.count(selector + '(') == row['require'],
                    f'{row["id"]}: selector count changed: {selector}')
        if row.get('variable'):
            variable = row['variable']['name']
            require(re.search(r'\blet\s+mut\s+' + re.escape(variable) + r'\s*:', body),
                    f'{row["id"]}: missing mutable local {variable}')
    require('position_riders' in targets['car-remote-rider'][0],
            'car-remote-rider: correction must run after the generic passenger seating pass')
    stock_tick = targets['car-remote-tick'][1]
    require(re.search(r'remote_player_head_turn\(m\)', stock_tick),
            'car-remote-tick: stock remote player head turn no longer exists')
    require(re.search(r'm\.previous_body_yaw\s*=\s*m\.body_yaw', stock_tick),
            'car-remote-tick: stock remote player body rotation no longer exists')
    remote_rider = (NATIVE / 'src/mixins/remote_rider.rs').read_text()
    require(re.search(r'for\s+index\s+in\s+0\.\.game\.mobs\.len\(\)', remote_rider),
            'car-remote-rider: helper must visit all tracked players after seating')
    require('previous_point' in remote_rider,
            'car-remote-rider: passenger interpolation must use the previous seat')
    modules = native['module']
    require(len(modules) == 1 and modules[0]['name'] == 'vehicleuke_roles'
            and modules[0]['visibility'] == 'pub(crate)', 'car roles support module is missing or has wrong visibility')
    roles = (NATIVE / modules[0]['source']).read_text()
    require('pub(crate) fn driver(' in roles and 'pub(crate) fn remaining(' in roles,
            'car roles support module must expose driver and remaining riders')
    leave = targets['car-guest-leave'][1]
    require('self.persist.removed_vehicles' in leave,
            'car-guest-leave: release_removed_vehicle target changed')
    leave_helper = (NATIVE / 'src/mixins/guest_leave.rs').read_text()
    require('guest_current_vehicle' in leave_helper and 'remaining(game, vehicle)' in leave_helper,
            'car-guest-leave: correction must use the committed rider state')
    require('passengers.clone()' in leave_helper,
            'car-guest-leave: remaining riders must receive the updated list')
    light = next(row for row in native['mixin'] if row['id'] == 'car-render-light')
    require(light['argument'] == 5 and light['selector'] == 'self.mod_entity_renderer_geometry',
            'car-render-light: the packed light argument changed')
    require('for height in [1, 2]' in (NATIVE / light['helper']).read_text(),
            'car-render-light: must sample above the chassis and roof')
    require(re.search(r'let\s+mut\s+entity:\s*EntityRenderState', targets['car-render-light'][1]),
            'car-render-light: the render-state local changed')
    require(re.search(r'let\s+block\s*=\s*\[', targets['car-render-light'][1]),
            'car-render-light: the floor block local changed')
    general = (game / TARGET_FILES['general']).read_text()
    struct = re.search(r'pub struct GeneralRow\s*\{', general)
    require(struct, 'Missing GeneralRow declaration')
    fields = set(re.findall(r'^\s*pub\s+(\w+)\s*:', block(general, struct.end() - 1), re.M))
    remote = (NATIVE / 'src/mixins/remote.rs').read_text()
    initializer = re.search(r'GeneralRow\s*\{', remote)
    require(initializer, 'Missing remote GeneralRow initializer')
    written = set(re.findall(r'^\s*(\w+)\s*[:,]', block(remote, initializer.end() - 1), re.M))
    missing = fields - written
    require(not missing, f'Remote spawn is missing GeneralRow fields: {", ".join(sorted(missing))}')
    require('pickable_override' in fields and 'row.pickable_override = None;' in remote,
            'Remote spawn must reset pickable_override on reused rows')
    vocabulary = (horizon / 'crates/horizon-mod-vocab/src/parts/entity_types.rs').read_text()
    require('fn set_general_entity_pickable(' in vocabulary,
            'Horizon no longer exposes general entity picking registration')
    require('registrar.set_general_entity_pickable("car", true)' in (NATIVE / 'src/lib.rs').read_text(),
            'VehicleUke must opt into general entity picking')
    require('pickable: false' in (horizon / 'crates/horizon-mod-api/src/parts/entity_types.rs').read_text(),
            'Horizon no longer defaults general entities to non-pickable')
    print(f'{manifest["version"]}: {len(targets)} mixins, GeneralRow fields and Horizon {native["game"]} / {native["horizon"][:7]} verified')


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--horizon', type=Path, required=True, help='exact Horizon source checkout')
    check(parser.parse_args().horizon)
