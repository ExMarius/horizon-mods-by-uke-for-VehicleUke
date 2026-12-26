# VehicleUke 0.2.13

Preview pentru Horizon 26.4.1, Nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84`.

## Ce este nou

- Centrează rotația tuturor roților: fiecare pivot se calculează acum din geometria reală a roții, nu din estimarea aproximativă a convertorului. Înainte, la unele modele (de exemplu Ferrari F40, F430, F812, McLaren 570S sau GT), axul roții era deplasat cu 3–6 cm, iar roata se învârtea excentric și tremura vizibil.
- Mută etrierele de frână și cablurile de frână de pe roată pe caroserie, la toate cele 25 de mașini. Înainte ele se învârteau împreună cu roata și se deplasau în cerc în jurul axului.
- Reduce geometria fiecărei mașini: corpul are circa 6.000 de triunghiuri, iar fiecare roată circa 600. Cele 24 de modele convertite au acum între 8.375 și 13.757 triunghiuri, în loc de până la 251.170; Huracán are 12.978, în loc de 66.554. Rendererul trimite un quad pentru fiecare triunghi în fiecare cadru, deci două mașini apropiate nu mai încarcă randarea.
- Volanul și pedalele Huracán rămân cu geometria exactă, ca mâinile și picioarele șoferului să atingă aceleași puncte. Toate roțile păstrează cele patru pivoturi, virarea roților din față și învârtirea.
- Păstrează catalogul cu **25 de mașini selectabile**, ID-urile stabile `0–24`, atlasurile separate și comportamentul șofer/pasager. Saves-urile vechi fără câmpul `model` revin la Huracán; release-urile 0.2.7–0.2.11 nu sunt suprascrise.

## Validare

Validarea GitHub Actions rulează pe Windows și Ubuntu cu SDK-ul și mixin-urile Horizon exacte, verifică pachetul și rulează testele de model, fizică, remote, mixin și preview. Simplificarea nu înlocuiește testarea texturilor și comportamentului în joc; testează versiunea într-o instanță separată.

## Instalare

În Horizon, deschide **Mods → Add from GitHub** și folosește adresa acestui release: `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.13-preview`. Apoi activează VehicleUke și alege **Build**. Alternativ, descarcă `vehicleuke-0.2.13-preview.hmod` din release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/`, fără să îl dezarhivi; adaugă `mod.vehicleuke:true` în `horizon-mods.txt`. Pentru testul în doi, host-ul și guest-ul, respectiv serverul și clientul, trebuie să folosească exact același fișier și aceeași versiune.

Nu folosi link de commit sau de branch pentru instalare: launcherul deschide arhiva mare a repository-ului în timp ce o descarcă și pe Windows poate eșua cu „Could not unpack the source”. Link-ul de release descarcă direct pachetul `.hmod`.

În joc: `/vehicle spawn` pornește Huracán, `/vehicle spawn ferrari-f488` pornește un alt model, `/vehicle cars` afișează catalogul și `/vehicle select` schimbă modelul celei mai apropiate mașini proprii și goale. Primul jucător este șofer (`W/A/S/D`, `Space`, `Sprint`), al doilea este pasager; ambele pot coborâ cu `Shift`. Dacă șoferul coboară, pasagerul rămas preia volanul. `F5` schimbă perspectiva.

Modele: Huracán **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** și cele 24 de modele din catalog, fiecare cu autor, sursă și licență CC BY 4.0 în `LICENSE-REFERENCE.md`. Geometriile și texturile importate sunt adaptate pentru Horizon; codul modului rămâne MIT.
