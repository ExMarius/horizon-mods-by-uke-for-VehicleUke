# VehicleUke 0.2.5

Mașină nativă pentru Horizon 26.4.1, cu geometrie procedurală originală. Nu importă un model existent. Pachetul instalabil este `vehicleuke-0.2.5-preview.hmod`. Această versiune mărește mașina și avatarul, aliniază șoferul la scaun, volan și pedale, și adaugă camera de urmărire. Păstrează ridicarea și reașezarea mașinii, orientarea și distanța parcursă. Compatibilă cu Nightly `ee172b7`.

## Instalare

1. Dacă instanța este fixată pe un Nightly mai vechi, selectează Nightly `ee172b7` pentru Minecraft `26.4.1`. Pentru o instalare nouă din GitHub, folosește **Add from GitHub** cu `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.5-preview`.
2. Dacă ai instalat 0.2.3 sau 0.2.4 din GitHub, folosește **Check for updates**; 0.2.5 are un tag nou și este stabil. Pentru pachetul local, descarcă `vehicleuke-0.2.5-preview.hmod` și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/` (lângă `options.txt`; creează folderul dacă lipsește). Nu îl dezarhiva.
3. În **Mods**, activează VehicleUke și alege **Build**. Modurile native rulează cu permisiunile contului; verifică sursele înainte de instalare. URL-ul repository-ului selectează ultimul release stabil când există unul.
4. În joc: `/vehicle spawn`, apoi click dreapta pe mașină. `W/A/S/D` conduc, `Space` frânează, `Sprint` accelerează și `Shift` coboară. `Shift + click dreapta` pe mașina goală o ridică în inventar; click dreapta cu obiectul `vehicleuke:car` o așează din nou, păstrând orientarea și distanța parcursă. `F5` schimbă perspectiva; `/vehicle list` și `/vehicle remove` sunt disponibile.

## Actualizări în launcher

**Check for updates** urmărește ultimul release stabil al repository-ului, nu release-urile marcate `prerelease` și nu fișierele încărcate din nou la același tag. Versiunile 0.1.0–0.2.2 sunt `prerelease`; 0.2.3, 0.2.4 și 0.2.5 sunt stabile. 0.2.3 a fost marcat stabil fără schimbarea tag-ului sau a fișierelor. Pentru actualizări viitoare, publică o versiune nouă ca release stabil, cu un tag nou, fără a suprascrie release-urile existente. Workflow-ul publică numai la cerere explicită, cu opțiunea `publish`; un simplu push nu modifică release-urile existente.

## Model

- `src/model.rs`: materiale, componente, măsurători, quad-uri și transformări; `src/model/exterior.rs` conține caroseria, capota, barele, farurile, oglinzile, cadrul deschis și arcurile; `src/model/interior.rs` conține scaunele, bordul, instrumentele, volanul, consola, pedalele și panourile ușilor.
- `src/model/wheels.rs`: patru roți simetrice, anvelope cu profil, jante, spițe, discuri și etriere. Geometria roților este locală; pivotul este centrul fiecărei roți. Doar roțile din față virează; toate se învârt.
- `src/model/collision.rs`: geometrie separată pentru coliziune, fără scaune sau geamuri. `src/mixins/bounds.rs` aplică o coliziune rotită; `src/mixins/seat*.rs` aliniază scaunul separat de coliziune. Entitatea se declară selectabilă, iar `src/mixins/target.rs` păstrează coliziunea rotită fără rezultate duplicate.
- `assets/vehicleuke/textures/gui/car/`: 11 PNG-uri originale, mici și opace, înregistrate și la runtime pentru a nu depinde de un resource pack. `assets/vehicleuke/textures/item/car.png` este pictograma obiectului de ridicare; definiția item/model este inclusă în pachet.
- `src/model/tests.rs`: teste pentru componente, simetrie, pivot, arcuri, normale, lipsa geamurilor și măsurători; `src/renderer.rs` testează randarea, fallback-ul și animația. `src/pose.rs` aliniază avatarul la mașină și poziționează mâinile șoferului pe volan; `tools/vehicleuke_mixin_tests.rs` și `tools/vehicleuke_remote_tests.rs` compilează separat mixin-urile de coborâre, orientare, spawn și selectare. `tools/vehicleuke_compatibility.py --horizon <checkout-exact>` verifică țintele și structura Horizon. `tools/vehicleuke_patch_test.py --horizon <checkout-exact> --mixins <horizon-mixins-exact>` planifică și aplică toate mixin-urile cu instrumentele launcherului; orientarea jucătorilor de la distanță se aplică după tick-ul complet al entităților.

Coordonate: origine la centrul de la sol; `+X` stânga, `+Y` sus, `+Z` față. Caroseria este scalată `1.38 / 1.25 / 1.92`; roțile au raza `0.396` și centrul la `Y=0.396`. Scaunul șoferului este la `(+0.4692, 0.825, -0.0864)`; Horizon scade `0.6` din atașamentul `0.75` pentru picioarele avatarului, iar șoldul scalat se află la `0.8259`. Volanul este la `(+0.4692, 1.15, +0.3264)`. Coliziunea separată are extinderile `±1.38`, `±2.60`, înălțime `1.65`; cullingul de randare este `±2.95` și `1.80`.

Volanul și pedalele sunt sincronizate cu avatarul; camera urmărește mașina, permite privirea liberă și respectă F5. La coborâre, perspectiva anterioară este restabilită.

## Preview offline și export

Deschide `docs/vehicleuke/index.html` din repository sau descarcă arhiva `vehicleuke-0.2.5-preview.zip` din release și deschide `index.html`. Nu are dependențe externe; camera, vizibilitatea componentelor, direcția/rotația roților și coliziunea sunt interactive. `car.obj`, `car.mtl`, `collision.obj` și `textures/` sunt exportate din aceeași geometrie Rust.

Pentru regenerare, din rădăcina repository-ului:

```sh
python3 tools/vehicleuke_assets.py
rustc --edition=2024 -O tools/vehicleuke_model_export.rs -o /tmp/vehicleuke-model-export
/tmp/vehicleuke-model-export --json /tmp/vehicleuke-model.json --obj docs/vehicleuke/car.obj --collision docs/vehicleuke/collision.obj --mtl docs/vehicleuke/car.mtl
python3 tools/vehicleuke_assets.py --preview /tmp/vehicleuke-model.json
```

Rezerva exactă a versiunii `0.1.3` este în `native/vehicleuke-backup/v0.1.3/`; nu se include în pachet.
