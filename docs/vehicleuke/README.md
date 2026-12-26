# VehicleUke 0.2.13 — preview offline

Deschide `index.html` într-un browser cu WebGL. Nu este nevoie de server sau internet. Trage pentru a roti, derulează pentru zoom, dublu-click pentru reset; tastele săgeți, `+`, `-` și `0` funcționează când canvas-ul are focus. Panoul permite camere presetate, vizibilitatea pieselor, coliziune, direcție, pedale și animație roți. Camera **Interior** ascunde exteriorul și roțile pentru a expune cockpitul și afișează șoferul și pasagerul de referință așezați în scaune, cu picioarele fixe în zona pedalei. Pedalele se mișcă separat, fără să mute picioarele avatarului; nu există marcaje sau animație de contacte. Legătura `?view=interior` deschide direct cockpitul.

Pentru preview live, rulează `python3 tools/vehicleuke_preview_server.py` din rădăcina repository-ului și deschide `http://localhost:4173`. Serverul urmărește sursele Rust și regenerează modelul; pagina se actualizează singur și păstrează camera și controalele. Dacă `rustc` nu este în `PATH`, folosește `--rustc /cale/către/rustc`. Fără server, preview-ul rămâne complet offline.

`model.js` este generat din aceeași geometrie Rust ca rendererul nativ. `car.obj`, `car.mtl`, `collision.obj` și `textures/` sunt exporturi ale aceleiași geometrie. Ține fișierele împreună când copiezi preview-ul. `textures/huracan.png` este atlasul texturilor modelului de referință. Studio rămâne preview-ul Huracán; modulul nativ 0.2.13 include catalogul celor 25 de mașini și comenzile `/vehicle spawn`, `/vehicle select` și `/vehicle cars`.

## Atribuire

**2019 Lamborghini Huracán EVO** de **Galaxy Car Showroom**, disponibil pe [Sketchfab](https://skfb.ly/pBZKS), licențiat [Creative Commons Attribution 4.0 International (CC BY 4.0)](https://creativecommons.org/licenses/by/4.0/). Geometria și texturile au fost adaptate pentru Horizon: coordonate, scalare, simplificare, atlas și separarea componentelor mobile. Licența modelului se aplică materialului importat, nu codului modului. Vezi `LICENSE-REFERENCE.md`.
