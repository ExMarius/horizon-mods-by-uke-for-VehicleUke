# VehicleUke 0.2.9

Preview pentru Horizon 26.4.1, Nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84`.

## Ce este nou

- Catalogul are **25 de mașini selectabile**: Huracán ID `0` și 24 de modele convertite, cu ID-uri stabile `1–24` și atlasuri separate.
- `/vehicle spawn [model]` creează modelul cerut sau Huracán implicit; `/vehicle cars` afișează catalogul; `/vehicle select [model]` lucrează pe cea mai apropiată mașină proprie și goală, iar fără argument ciclă modelele.
- Selecția modelului este păstrată în attachment-ul entității și în obiectul de ridicare. Saves-urile vechi, fără câmpul `model`, revin la Huracán; release-urile publicate anterior nu sunt suprascrise.
- Geometria, interiorul și pozițiile scaunelor Huracán, precum și comportamentul șofer/pasager și preluarea volanului la coborârea șoferului, rămân nemodificate.
- Testele de catalog verifică decodarea tuturor mesh-urilor și încadrarea lor în anvelopa conservatoare de coliziune și culling; conversia și randările de diagnostic nu sunt prezentate ca validare runtime a texturilor.
- Păstrează camera de urmărire/F5, ridicarea/reașezarea mașinii, orientarea și distanța parcursă.

## Instalare

În Horizon, deschide **Mods → Add from GitHub** și folosește adresa acestui release: `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.9-preview`. Apoi activează VehicleUke și alege **Build**. Alternativ, descarcă `vehicleuke-0.2.9-preview.hmod` din release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/`, fără să îl dezarhivi; adaugă `mod.vehicleuke:true` în `horizon-mods.txt`. Testează într-o instanță separată și verifică sursele înainte de a permite cod nativ. Pentru testul în doi, host-ul și guest-ul, respectiv serverul și clientul, trebuie să folosească exact același fișier și aceeași versiune.

În joc: `/vehicle spawn` pornește Huracán, `/vehicle spawn ferrari-f488` pornește un alt model, `/vehicle cars` afișează catalogul și `/vehicle select` schimbă modelul celei mai apropiate mașini proprii și goale. Primul jucător este șofer (`W/A/S/D`, `Space`, `Sprint`), al doilea este pasager; ambele pot coborâ cu `Shift`. Dacă șoferul coboară, pasagerul rămas preia volanul. `F5` schimbă perspectiva.

Modele: Huracán **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** și cele 24 de modele din catalog, fiecare cu autor, sursă și licență CC BY 4.0 în `LICENSE-REFERENCE.md`. Geometriile și texturile importate sunt adaptate pentru Horizon; codul modului rămâne MIT.
