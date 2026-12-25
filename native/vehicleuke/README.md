# VehicleUke 0.2.8

Mașină nativă pentru Horizon 26.4.1, bazată pe modelul real **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom**, licențiat [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) ([referință](https://skfb.ly/pBZKS)). Pachetul instalabil este `vehicleuke-0.2.8-preview.hmod`. Această versiune corectează poziția șoferului și a pasagerului, rotația întregului volan, iluminarea în mișcare și contactul cu solul lângă blocuri; păstrează modelul de referință, camera de urmărire, ridicarea și reașezarea mașinii, orientarea și distanța parcursă. În preview, avatarurile stau așezate cu picioarele fixe, fără marcaje sau animație de contacte la pedale. Compatibilă cu Nightly `ee172b7`. Versiunea 0.2.8 corectează compilarea funcțiilor injectate în crate-ul patched Horizon.

## Instalare

1. Dacă instanța este fixată pe un Nightly mai vechi, selectează Nightly `ee172b7` pentru Minecraft `26.4.1`. Pentru o instalare nouă din GitHub, folosește **Add from GitHub** cu `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.8-preview`.
2. Dacă ai instalat 0.2.3–0.2.7 din GitHub, folosește **Check for updates**. Pentru instalarea manuală, descarcă `vehicleuke-0.2.8-preview.hmod` din același release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/` (lângă `options.txt`; creează folderul dacă lipsește). Nu îl dezarhiva. Adaugă `mod.vehicleuke:true` în fișierul `horizon-mods.txt`, lângă `options.txt`.
3. În **Mods**, activează VehicleUke și alege **Build**. Modurile native rulează cu permisiunile contului; verifică sursele înainte de instalare. URL-ul repository-ului selectează ultimul release stabil când există unul.
4. În joc: `/vehicle spawn`, apoi click dreapta pe mașină. Primul jucător urcat este șofer: `W/A/S/D` conduc, `Space` frânează, `Sprint` accelerează și `Shift` coboară. Al doilea este pasager și poate coborâ cu `Shift`; un al treilea jucător este respins. Dacă șoferul coboară, pasagerul rămas preia volanul. `Shift + click dreapta` pe mașina goală o ridică în inventar; click dreapta cu obiectul `vehicleuke:car` o așează din nou, păstrând orientarea și distanța parcursă. `F5` schimbă perspectiva; `/vehicle list` și `/vehicle remove` sunt disponibile.

## Stare pentru test

Versiunea **0.2.8 este preview pentru GitHub**. Pachetul este verificat structural și prin validarea automată GitHub Actions împotriva SDK-ului Horizon exact. Testează-l într-o instanță separată, nu pe o lume importantă. Dacă build-ul eșuează, trimite conținutul fișierului `native/build.log` din instanță.

Pentru testul șofer/pasager rulează aceeași versiune pe host și pe guest: host-ul pornește mașina cu `/vehicle spawn`, ambele persoane dau click dreapta, apoi verifică cine conduce și cine este pasager. Pentru server dedicat, aceeași versiune trebuie rulată pe server și pe client.

## Actualizări în launcher

**Check for updates** urmărește ultimul release stabil al repository-ului, nu release-urile marcate `prerelease` și nu fișierele încărcate din nou la același tag. Versiunile 0.1.0–0.2.2 sunt `prerelease`; 0.2.3, 0.2.4, 0.2.5, 0.2.6, 0.2.7 și 0.2.8 sunt stabile. 0.2.3 a fost marcat stabil fără schimbarea tag-ului sau a fișierelor. Pentru actualizări viitoare, publică o versiune nouă ca release stabil, cu un tag nou, fără a suprascrie release-urile existente. Workflow-ul publică numai la cerere explicită, cu opțiunea `publish`; un simplu push nu modifică release-urile existente.

## Model

- `src/model.rs` și `src/model/reference.rs`: materiale, componente și transformări; cititorul încarcă `assets/vehicleuke/model/huracan.mesh` și `huracan.rgba` (atlas 512×512). Geometria este separată pe 46 de componente vizibile, inclusiv cockpit, scaune, bord, volan, pedale, uși, faruri și geamuri; roțile sunt componente separate.
- Roțile păstrează pivoturile asimetrice și geometria originală. Geometria lor este locală; doar roțile din față virează, toate se învârt.
- `src/model/collision.rs`: geometrie separată pentru coliziune, fără scaune sau geamuri. `src/mixins/bounds.rs` aplică o coliziune rotită; `src/mixins/seat*.rs` aliniază scaunul separat de coliziune. Entitatea se declară selectabilă, iar `src/mixins/target.rs` păstrează coliziunea rotită fără rezultate duplicate.
- `assets/vehicleuke/textures/gui/car/`: 11 PNG-uri de rezervă pentru geometria legacy; modelul de referință folosește atlasul din `assets/vehicleuke/model/huracan.rgba`. `assets/vehicleuke/textures/item/car.png` este pictograma obiectului de ridicare; definiția item/model este inclusă în pachet.
- `src/model/tests.rs`: teste pentru componente, pivoturi, normale, geamuri și măsurători; `src/renderer.rs` testează randarea, fallback-ul și animația. `src/pose.rs` aliniază avatarul la mașină și poziționează mâinile șoferului pe volan; `tools/vehicleuke_mixin_tests.rs` și `tools/vehicleuke_remote_tests.rs` compilează separat mixin-urile de coborâre, orientare, spawn și selectare. `tools/vehicleuke_compatibility.py --horizon <checkout-exact>` verifică țintele și structura Horizon. `tools/vehicleuke_patch_test.py --horizon <checkout-exact> --mixins <horizon-mixins-exact>` planifică și aplică toate mixin-urile cu instrumentele launcherului; orientarea jucătorilor de la distanță se aplică după tick-ul complet al entităților.

Coordonate: origine la centrul de la sol; `+X` stânga, `+Y` sus, `+Z` față. Modelul are aproximativ `5.16` blocuri lungime, roțile din față au raza `0.3886` și cele din spate `0.4080`. Scaunul șoferului este la `(+0.44, +0.3075, +0.15)`; volanul este la `(+0.417, 0.80, +0.37)`. Coliziunea separată are extinderile `±1.38`, `±2.60`, înălțime `1.65`; cullingul de randare este `±2.95` și `1.80`.

Volanul și pedalele sunt sincronizate cu avatarul; camera urmărește mașina, permite privirea liberă și respectă F5. La coborâre, perspectiva anterioară este restabilită.

## Preview offline și export

Deschide `docs/vehicleuke/index.html` din repository sau descarcă arhiva `vehicleuke-0.2.8-preview.zip` din release și deschide `index.html`. Nu are dependențe externe; camera, vizibilitatea componentelor, direcția/rotația roților și coliziunea sunt interactive. `car.obj`, `car.mtl`, `collision.obj` și `textures/` sunt exportate din aceeași geometrie Rust.

Pentru regenerare, din rădăcina repository-ului:

```sh
python3 tools/vehicleuke_assets.py
rustc --edition=2024 -O tools/vehicleuke_model_export.rs -o /tmp/vehicleuke-model-export
/tmp/vehicleuke-model-export --json /tmp/vehicleuke-model.json --obj docs/vehicleuke/car.obj --collision docs/vehicleuke/collision.obj --mtl docs/vehicleuke/car.mtl
python3 tools/vehicleuke_assets.py --preview /tmp/vehicleuke-model.json
```

## Atribuire model

**2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom**: [Sketchfab](https://skfb.ly/pBZKS), [Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/). Geometria și texturile au fost scalate și convertite, simplificate și reorganizate în componente; detalii și sursă verificată în `LICENSE-REFERENCE.md`. Licența CC BY 4.0 se aplică modelului de referință, nu codului MIT al modului.

Rezerva exactă a versiunii `0.1.3` este în `native/vehicleuke-backup/v0.1.3/`; nu se include în pachet.
