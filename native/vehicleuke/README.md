# VehicleUke 0.2.15

Mod nativ pentru Horizon 26.4.1, cu **25 de mașini selectabile**: modelul de referință **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** și 24 de modele convertite, toate cu atribuire CC BY 4.0. Pachetul instalabil este `vehicleuke-0.2.15-preview.hmod`. Versiunea desenează caroseria și fiecare roată ca piese precompilate: geometria revine la un detaliu apropiat de cel dinainte (circa 18.000 de triunghiuri pentru caroserie și 2.000 pentru fiecare roată), iar motorul desenează fiecare piesă într-un singur apel, deci mașinile arată ca înainte fără lag. Păstrează animația roților, catalogul, atlasurile separate, geometria și interiorul Huracán, pozițiile scaunelor, camera de urmărire, ridicarea/reașezarea mașinii și comportamentul șofer/pasager. Preview-ul offline rămâne Studio pentru modelul de referință. Compatibilă cu Nightly `ee172b7`.

## Instalare

1. Dacă instanța este fixată pe un Nightly mai vechi, selectează Nightly `ee172b7` pentru Minecraft `26.4.1`. Pentru o instalare nouă din GitHub, folosește **Add from GitHub** cu `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.15-preview`.
2. Dacă ai instalat 0.2.3–0.2.13 din GitHub, folosește **Check for updates**. Pentru instalarea manuală, descarcă `vehicleuke-0.2.15-preview.hmod` din același release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/` (lângă `options.txt`; creează folderul dacă lipsește). Nu îl dezarhiva. Adaugă `mod.vehicleuke:true` în fișierul `horizon-mods.txt`, lângă `options.txt`.
3. În **Mods**, activează VehicleUke și alege **Build**. Modurile native rulează cu permisiunile contului; verifică sursele înainte de instalare. URL-ul repository-ului selectează ultimul release stabil când există unul.
4. În joc: `/vehicle spawn` creează Huracán; `/vehicle spawn ferrari-f488` creează un model dat, iar `/vehicle cars` afișează ID-urile și slug-urile celor 25 de modele. `/vehicle select` alege cea mai apropiată mașină proprie și goală; fără argument ciclă modelele, iar `/vehicle select ferrari-f488` selectează explicit un model. Primul jucător urcat este șofer: `W/A/S/D` conduc, `Space` frânează, `Sprint` accelerează și `Shift` coboară. Al doilea este pasager și poate coborâ cu `Shift`; un al treilea jucător este respins. Dacă șoferul coboară, pasagerul rămas preia volanul. `Shift + click dreapta` pe mașina goală o ridică în inventar; click dreapta cu obiectul `vehicleuke:car` o așează din nou, păstrând modelul, orientarea și distanța parcursă. `F5` schimbă perspectiva; `/vehicle list` și `/vehicle remove` sunt disponibile.

## Stare pentru test

Versiunea **0.2.15 este preview pentru GitHub**. Pachetul este verificat structural și prin validarea automată GitHub Actions împotriva SDK-ului Horizon exact; conversia și randările de diagnostic nu înlocuiesc testarea texturilor și comportamentului în joc. Testează-l într-o instanță separată, nu pe o lume importantă. Dacă build-ul eșuează, trimite conținutul fișierului `native/build.log` din instanță.

Pentru testul șofer/pasager rulează aceeași versiune pe host și pe guest: host-ul pornește mașina cu `/vehicle spawn`, ambele persoane dau click dreapta, apoi verifică cine conduce și cine este pasager. Pentru server dedicat, aceeași versiune trebuie rulată pe server și pe client.

## Actualizări în launcher

**Check for updates** urmărește ultimul release stabil al repository-ului, nu release-urile marcate `prerelease` și nu fișierele încărcate din nou la același tag. Versiunile 0.1.0–0.2.2 sunt `prerelease`; 0.2.3, 0.2.4, 0.2.5, 0.2.6, 0.2.7, 0.2.8, 0.2.9, 0.2.10, 0.2.11, 0.2.12, 0.2.13 și 0.2.15 sunt stabile. 0.2.3 a fost marcat stabil fără schimbarea tag-ului sau a fișierelor. Pentru actualizări viitoare, publică o versiune nouă ca release stabil, cu un tag nou, fără a suprascrie release-urile existente. Workflow-ul publică numai la cerere explicită, cu opțiunea `publish`; un simplu push nu modifică release-urile existente.

## Model

- `src/model.rs` și `src/model/reference.rs`: materialele, componentele și transformările Huracán; cititorul încarcă `assets/vehicleuke/model/huracan.mesh` și `huracan.rgba` (atlas 512×512). Geometria este separată pe 46 de componente vizibile, inclusiv cockpit, scaune, bord, volan, pedale, uși, faruri și geamuri; roțile sunt componente separate.
- `src/model/catalog.rs`, `src/model/catalog_data.rs` și `assets/vehicleuke/model/`: catalogul cu 25 de intrări, ID-urile stabile `0–24`, cititorul VUCA și cele 24 de perechi mesh/atlas convertite. Fiecare mașină are circa 18.000 de triunghiuri pentru corp și câte 2.000 pentru fiecare roată; modelele convertite au între 12.758 și 27.338 triunghiuri. iar Huracán 29.010. Volanul și pedalele Huracán rămân neatinse. Formatul VUCA versiunea 2 păstrează tabelul de pivoturi al roților. Huracán păstrează cititorul și geometria specializată; celelalte modele folosesc același format normalizat.
- Roțile Huracán păstrează pivoturile asimetrice și geometria originală. Geometria lor este locală; doar roțile din față virează, toate se învârt. Toate cele 24 de modele convertite au câte patru roți separate, cu pivotul calculat din centrul geometric al roții; etrierele și cablurile de frână rămân fixe pe caroserie. Roțile din față virează, toate se învârt.
- `src/model/collision.rs`: geometrie separată pentru coliziune, fără scaune sau geamuri. `src/mixins/bounds.rs` aplică o coliziune rotită; `src/mixins/seat*.rs` aliniază scaunul separat de coliziune. Entitatea se declară selectabilă, iar `src/mixins/target.rs` păstrează coliziunea rotită fără rezultate duplicate. Testele de catalog verifică că toate mesh-urile încape în anvelopa conservatoare folosită și la spawn, și la culling.
- `assets/vehicleuke/textures/gui/car/`: 11 PNG-uri de rezervă pentru geometria legacy; modelul de referință folosește atlasul din `assets/vehicleuke/model/huracan.rgba`. Rendererul desenează caroseria, volanul, pedalele și roțile ca modele precompilate (`src/bake.rs`): fiecare material este o textură mică separată în `assets/vehicleuke/textures/gui/model/`, iar modelele JSON sunt în `assets/vehicleuke/models/car/<slug>/`. Atlasurile dinamice rămân doar ca rezervă. `assets/vehicleuke/textures/item/car.png` este pictograma obiectului de ridicare; definiția item/model este inclusă în pachet.
- `src/model/tests.rs`: teste pentru componente, pivoturi, normale, geamuri, măsurători și limitele catalogului; `src/renderer.rs` testează randarea, fallback-ul și animația. `src/pose.rs` aliniază avatarul la mașină și poziționează mâinile șoferului pe volan; `tools/vehicleuke_mixin_tests.rs` și `tools/vehicleuke_remote_tests.rs` compilează separat mixin-urile de coborâre, orientare, spawn și selectare. `tools/vehicleuke_compatibility.py --horizon <checkout-exact>` verifică țintele și structura Horizon. `tools/vehicleuke_patch_test.py --horizon <checkout-exact> --mixins <horizon-mixins-exact>` planifică și aplică toate mixin-urile cu instrumentele launcherului; orientarea jucătorilor de la distanță se aplică după așezarea pasagerilor.

Coordonate: origine la centrul de la sol; `+X` stânga, `+Y` sus, `+Z` față. Modelul Huracán are aproximativ `5.16` blocuri lungime, roțile din față au raza `0.3886` și cele din spate `0.4080`. Scaunul șoferului este la `(+0.44, +0.3075, +0.15)`; volanul este la `(+0.417, 0.80, +0.37)`. Coliziunea separată are extinderile `±1.38`, `±2.60`, înălțime `1.65`; cullingul de randare este `±2.95` și `1.80`. Modelele convertite sunt normalizate în aceeași anvelopă conservatoare, fără a modifica aceste măsurători Huracán.

Volanul și pedalele Huracán sunt sincronizate cu avatarul; camera urmărește mașina, permite privirea liberă și respectă F5. La coborâre, perspectiva anterioară este restabilită. Selecția modelului este păstrată în attachment-ul entității; saves-urile vechi fără câmpul `model` revin la Huracán (`ID 0`).

## Preview offline și export

Deschide `docs/vehicleuke/index.html` din repository sau descarcă arhiva `vehicleuke-0.2.15-preview.zip` din release și deschide `index.html`. Studio afișează modelul de referință Huracán; catalogul celor 25 de mașini este în modul nativ. Nu are dependențe externe; camera, vizibilitatea componentelor, direcția/rotația roților și coliziunea sunt interactive. `car.obj`, `car.mtl`, `collision.obj` și `textures/` sunt exportate din aceeași geometrie Rust.

Pentru regenerare, din rădăcina repository-ului:

```sh
python3 tools/vehicleuke_assets.py
rustc --edition=2024 -O tools/vehicleuke_model_export.rs -o /tmp/vehicleuke-model-export
/tmp/vehicleuke-model-export --json /tmp/vehicleuke-model.json --obj docs/vehicleuke/car.obj --collision docs/vehicleuke/collision.obj --mtl docs/vehicleuke/car.mtl
python3 tools/vehicleuke_assets.py --preview /tmp/vehicleuke-model.json
```

## Atribuire model

**2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom**: [Sketchfab](https://skfb.ly/pBZKS), [Creative Commons Attribution 4.0 International](https://creativecommons.org/licenses/by/4.0/). Geometria și texturile au fost scalate și convertite, simplificate și reorganizate în componente. Celelalte 24 de modele au autori, surse și înregistrări CC BY 4.0 proprii, păstrate în `LICENSE-REFERENCE.md`. Licența CC BY 4.0 se aplică modelelor importate, nu codului MIT al modului.

Rezerva exactă a versiunii `0.1.3` este în `native/vehicleuke-backup/v0.1.3/`; nu se include în pachet.
