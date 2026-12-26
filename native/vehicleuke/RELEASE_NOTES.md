# VehicleUke 0.2.10

Preview pentru Horizon 26.4.1, Nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84`.

## Ce este nou

- Adaugă animația roților pentru toate cele 24 de modele convertite: convertorul detectează cele patru roți și scrie pivotul și raza lor în mesh-ul VUCA versiunea 2, iar cititorul și rendererul folosesc aceleași unghiuri de virare și învârtire ca la Huracán.
- Păstrează catalogul cu **25 de mașini selectabile**, ID-urile stabile `0–24`, selecția ocupării, ciclarea `CAR_COUNT` și regresia limitelor catalogului.
- Corectează animația vizibilă a volanului: roata se rotește în direcția corectă, iar prinderea mâinilor și preview-ul folosesc același unghi semnat. Fizica și direcția roților față nu sunt schimbate.
- Corectează avatarul jucătorului remote: pasagerii primesc scaune separate, poziția anterioară este interpolată din scaunul anterior al mașinii, iar corecția rulează după așezarea generică a pasagerilor. Fallback-ul pentru ordinea lipsă nu mai acordă scaunul de șofer tuturor pasagerilor.
- Saves-urile vechi fără câmpul `model` revin la Huracán; release-urile 0.2.7, 0.2.8 și 0.2.9 nu sunt suprascrise.

## Validare

Validarea GitHub Actions rulează pe Windows și Ubuntu cu SDK-ul și mixin-urile Horizon exacte, verifică pachetul și rulează testele de model, fizică, remote, mixin și preview. Conversia și randările de diagnostic nu înlocuiesc testarea texturilor și comportamentului în joc; testează versiunea într-o instanță separată.

## Instalare

În Horizon, deschide **Mods → Add from GitHub** și folosește adresa acestui release: `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.10-preview`. Apoi activează VehicleUke și alege **Build**. Alternativ, descarcă `vehicleuke-0.2.10-preview.hmod` din release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/`, fără să îl dezarhivi; adaugă `mod.vehicleuke:true` în `horizon-mods.txt`. Pentru testul în doi, host-ul și guest-ul, respectiv serverul și clientul, trebuie să folosească exact același fișier și aceeași versiune.

În joc: `/vehicle spawn` pornește Huracán, `/vehicle spawn ferrari-f488` pornește un alt model, `/vehicle cars` afișează catalogul și `/vehicle select` schimbă modelul celei mai apropiate mașini proprii și goale. Primul jucător este șofer (`W/A/S/D`, `Space`, `Sprint`), al doilea este pasager; ambele pot coborâ cu `Shift`. Dacă șoferul coboară, pasagerul rămas preia volanul. `F5` schimbă perspectiva.

Modele: Huracán **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** și cele 24 de modele din catalog, fiecare cu autor, sursă și licență CC BY 4.0 în `LICENSE-REFERENCE.md`. Geometriile și texturile importate sunt adaptate pentru Horizon; codul modului rămâne MIT.
