# VehicleUke 0.2.14

Preview pentru Horizon 26.4.1, Nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84`.

## Ce este nou

- Caroseria și fiecare roată sunt acum modele precompilate, încărcate de motor prin tipul de model al modului. Rendererul desenează mașina în câteva apeluri (caroserie, volan, pedale, patru roți) în loc de un apel pentru fiecare triunghi. Geamurile, luminile aprinse și fețele interioare duble au fiecare modelul lor separat.
- Geometria revine la un detaliu apropiat de cel dinainte: caroseria are circa 18.000 de triunghiuri, iar fiecare roată circa 2.000. Cele 24 de modele convertite au între 12.758 și 27.338 triunghiuri, iar Huracán 29.010. Fiecare material are propria textură mică, cu aceeași calitate ca tile-ul din atlasul 512×512.
- Volanul și pedalele Huracán rămân cu geometria exactă, ca mâinile și picioarele șoferului să atingă aceleași puncte. Toate roțile păstrează cele patru pivoturi, virarea roților din față și învârtirea. Dacă un model nu se încarcă, rendererul revine la vechea desenare cu atlasul dinamic.
- Păstrează catalogul cu **25 de mașini selectabile**, ID-urile stabile `0–24`, atlasurile separate și comportamentul șofer/pasager. Saves-urile vechi fără câmpul `model` revin la Huracán; release-urile anterioare nu sunt suprascrise.

## Validare

Validarea GitHub Actions rulează pe Windows și Ubuntu cu SDK-ul și mixin-urile Horizon exacte, verifică pachetul și rulează testele de model, fizică, remote, mixin și preview. Randarea cu modele precompilate nu înlocuiește testarea texturilor și comportamentului în joc; testează versiunea într-o instanță separată.

## Instalare

În Horizon, deschide **Mods → Add from GitHub** și folosește adresa acestui release: `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.14-preview`. Apoi activează VehicleUke și alege **Build**. Alternativ, descarcă `vehicleuke-0.2.14-preview.hmod` din release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/`, fără să îl dezarhivi; adaugă `mod.vehicleuke:true` în `horizon-mods.txt`. Pentru testul în doi, host-ul și guest-ul, respectiv serverul și clientul, trebuie să folosească exact același fișier și aceeași versiune.

Nu folosi link de commit sau de branch pentru instalare: launcherul deschide arhiva mare a repository-ului în timp ce o descarcă și pe Windows poate eșua cu „Could not unpack the source”. Link-ul de release descarcă direct pachetul `.hmod`.

În joc: `/vehicle spawn` pornește Huracán, `/vehicle spawn ferrari-f488` pornește un alt model, `/vehicle cars` afișează catalogul și `/vehicle select` schimbă modelul celei mai apropiate mașini proprii și goale. Primul jucător este șofer (`W/A/S/D`, `Space`, `Sprint`), al doilea este pasager; ambele pot coborâ cu `Shift`. Dacă șoferul coboară, pasagerul rămas preia volanul. `F5` schimbă perspectiva.

Modele: Huracán **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** și cele 24 de modele din catalog, fiecare cu autor, sursă și licență CC BY 4.0 în `LICENSE-REFERENCE.md`. Geometriile și texturile importate sunt adaptate pentru Horizon; codul modului rămâne MIT.
