# VehicleUke 0.2.1

Mașină nativă pentru Horizon 26.3, cu geometrie procedurală originală. Nu importă un model existent. Pachetul instalabil este `vehicleuke-0.2.1-preview.hmod`. Această versiune corectează eroarea de compilare a mixin-ului de coborâre din `0.2.0`.

## Instalare

1. Șterge versiunile anterioare din launcher.
2. În Horizon: **Mods → Add from GitHub**; introdu URL-ul release-ului `vehicleuke-v0.2.1-preview`.
3. Alege **I read it and trust it: install**, apoi **Build**. Modurile native rulează cu permisiunile contului; verifică sursele înainte de instalare.
4. În joc: `/vehicle spawn`, apoi click dreapta pe mașină. `W/A/S/D` conduc, `Space` frânează, `Sprint` accelerează și `Shift` coboară. `/vehicle list` și `/vehicle remove` sunt disponibile.

## Model

- `src/model.rs`: materiale, componente, măsurători, quad-uri și transformări; `src/model/exterior.rs` conține caroseria, capota, barele, farurile, oglinzile, cadrul deschis și arcurile; `src/model/interior.rs` conține scaunele, bordul, instrumentele, volanul, consola, pedalele și panourile ușilor.
- `src/model/wheels.rs`: patru roți simetrice, anvelope cu profil, jante, spițe, discuri și etriere. Geometria roților este locală; pivotul este centrul fiecărei roți. Doar roțile din față virează; toate se învârt.
- `src/model/collision.rs`: geometrie separată pentru coliziune, fără scaune sau geamuri. `src/mixins/bounds.rs` aplică o coliziune rotită; `src/mixins/seat*.rs` aliniază scaunul separat de coliziune.
- `assets/vehicleuke/textures/gui/car/`: 11 PNG-uri originale, mici și opace, înregistrate și la runtime pentru a nu depinde de un resource pack.
- `src/model/tests.rs`: teste pentru componente, simetrie, pivot, arcuri, normale, lipsa geamurilor și măsurători; `src/renderer.rs` testează randarea, fallback-ul și animația. `tools/vehicleuke_mixin_tests.rs` compilează separat mixin-ul de coborâre și verifică împrumutul mutabil și comportamentul scaunului.

Coordonate: origine la centrul de la sol; `+X` stânga, `+Y` sus, `+Z` față. Scaunul șoferului este la `(+0.34, 0.58, -0.13)`; Horizon scade `0.6` din atașamentul `1.18`. Coliziunea separată are extinderile `±0.99`, `±1.30`, înălțime `1.25`; cullingul de randare este `±1.65` și `1.40`.

## Preview offline și export

Deschide `docs/vehicleuke/index.html` din repository sau descarcă arhiva `vehicleuke-0.2.1-preview.zip` din release și deschide `index.html`. Nu are dependențe externe; camera, vizibilitatea componentelor, direcția/rotația roților și coliziunea sunt interactive. `car.obj`, `car.mtl`, `collision.obj` și `textures/` sunt exportate din aceeași geometrie Rust.

Pentru regenerare, din rădăcina repository-ului:

```sh
python3 tools/vehicleuke_assets.py
rustc --edition=2024 -O tools/vehicleuke_model_export.rs -o /tmp/vehicleuke-model-export
/tmp/vehicleuke-model-export --json /tmp/vehicleuke-model.json --obj docs/vehicleuke/car.obj --collision docs/vehicleuke/collision.obj --mtl docs/vehicleuke/car.mtl
python3 tools/vehicleuke_assets.py --preview /tmp/vehicleuke-model.json
```

Rezerva exactă a versiunii `0.1.3` este în `native/vehicleuke-backup/v0.1.3/`; nu se include în pachet.
