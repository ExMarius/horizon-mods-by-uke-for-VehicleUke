# VehicleUke 0.2.15

Preview pentru Horizon 26.4.1, Nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84`.

## Ce este nou

- Rezolvat: mașinile erau invizibile în 0.2.14. Cauza era locul texturilor mici ale modelelor precompilate: motorul Horizon desenează modelele precompilate ale entităților cu atlasul GUI, iar texturile din `textures/model/` nu ajungeau în acel atlas. Fiecare material are acum textura în `assets/vehicleuke/textures/gui/model/`, iar modelele JSON o referă ca `vehicleuke:gui/model/...`.
- Rendererul verifică toate cele patru treceri ale fiecărei piese (principală, geam, lumină, lumină-geam). Dacă o mașină nu are toate modelele precompilate, revine la vechea desenare cu atlasul dinamic, deci nu mai poate rămâne invizibilă.
- Se păstrează tot din 0.2.14: caroseria și fiecare roată sunt piese precompilate (circa 18.000 de triunghiuri pentru caroserie și 2.000 pentru fiecare roată), Huracán are volanul și pedalele exacte, iar catalogul are **25 de mașini selectabile** cu ID-uri stabile `0–24`.

## Validare

Validarea GitHub Actions rulează pe Windows și Ubuntu cu SDK-ul și mixin-urile Horizon exacte, verifică pachetul și rulează testele de model, fizică, remote, mixin și preview. Randarea cu modele precompilate nu înlocuiește testarea texturilor și comportamentului în joc; testează versiunea într-o instanță separată.

## Instalare

În Horizon, deschide **Mods → Add from GitHub** și folosește adresa acestui release: `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.15-preview`. Apoi activează VehicleUke și alege **Build**. Alternativ, descarcă `vehicleuke-0.2.15-preview.hmod` din release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/`, fără să îl dezarhivi; adaugă `mod.vehicleuke:true` în `horizon-mods.txt`. Pentru testul în doi, host-ul și guest-ul, respectiv serverul și clientul, trebuie să folosească exact același fișier și aceeași versiune.

Nu folosi link de commit sau de branch pentru instalare: launcherul deschide arhiva mare a repository-ului în timp ce o descarcă și pe Windows poate eșua cu „Could not unpack the source”. Link-ul de release descarcă direct pachetul `.hmod`.

În joc: `/vehicle spawn` pornește Huracán, `/vehicle spawn ferrari-f488` pornește un alt model, `/vehicle cars` afișează catalogul și `/vehicle select` schimbă modelul celei mai apropiate mașini proprii și goale. Primul jucător este șofer (`W/A/S/D`, `Space`, `Sprint`), al doilea este pasager; ambele pot coborâ cu `Shift`. Dacă șoferul coboară, pasagerul rămas preia volanul. `F5` schimbă perspectiva.

Modele: Huracán **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** și cele 24 de modele din catalog, fiecare cu autor, sursă și licență CC BY 4.0 în `LICENSE-REFERENCE.md`. Geometriile și texturile importate sunt adaptate pentru Horizon; codul modului rămâne MIT.
