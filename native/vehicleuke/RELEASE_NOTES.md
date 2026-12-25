# VehicleUke 0.2.8

Preview pentru Horizon 26.4.1, Nightly `ee172b7b26ebc080a62d0914363e5e3c4de68c84`.

## Ce este nou

- Corectează compilarea funcțiilor injectate în crate-ul patched Horizon: helper-ul de scaune nu mai referă `crate::model`, inexistent în acel crate.
- Șoferul și pasagerul sunt așezați pe pernele scaunelor, cu picioarele fixe în zona pedalei; preview-ul și modelul nativ folosesc aceeași geometrie, fără marcaje sau animație de contacte.
- Întregul volan se rotește, inclusiv marginea și cusăturile; coloana și comenzile fixe rămân separate.
- Iluminarea mașinii eșantionează și deasupra șasiului/acoperișului, ca să nu se întunece când trece peste teren sau blocuri apropiate.
- Mașina nu mai încearcă să urce blocuri întregi; poate trece peste plăci de jumătate de bloc și verifică solul și când este parcată.
- Păstrează modelul Huracán EVO 2019, cele 46 de componente, roțile animate, camera de urmărire/F5 și ridicarea/reașezarea mașinii.

## Instalare

În Horizon, deschide **Mods → Add from GitHub** și folosește adresa acestui release: `https://github.com/ExMarius/horizon-mods-by-uke-for-VehicleUke/releases/tag/vehicleuke-v0.2.8-preview`. Apoi activează VehicleUke și alege **Build**. Alternativ, descarcă `vehicleuke-0.2.8-preview.hmod` din release și copiază-l ca `vehicleuke.hmod` în folderul instanței `horizon-native-mods/`, fără să îl dezarhivi; adaugă `mod.vehicleuke:true` în `horizon-mods.txt`. Testează într-o instanță separată și verifică sursele înainte de a permite cod nativ. Pentru testul în doi, host-ul și guest-ul, respectiv serverul și clientul, trebuie să folosească exact același fișier și aceeași versiune.

În joc: `/vehicle spawn`, apoi click dreapta pentru a urca. Primul jucător este șofer (`W/A/S/D`, `Space`, `Sprint`), al doilea este pasager; ambele pot coborâ cu `Shift`. Dacă șoferul coboară, pasagerul rămas preia volanul. `F5` schimbă perspectiva.

Model: **2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom** ([Sketchfab](https://skfb.ly/pBZKS)), [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/). Geometrie scalată, simplificată și separată în componente; atlas de texturi pentru Horizon. Detalii în `LICENSE-REFERENCE.md`.
