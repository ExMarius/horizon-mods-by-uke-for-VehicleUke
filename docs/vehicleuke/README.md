# VehicleUke 0.2.5 — preview offline

Deschide `index.html` într-un browser cu WebGL. Nu este nevoie de server sau internet. Trage pentru a roti, derulează pentru zoom, dublu-click pentru reset; tastele săgeți, `+`, `-` și `0` funcționează când canvas-ul are focus. Panoul permite camere presetate, vizibilitatea pieselor, coliziune, direcție, pedale și animație roți. Camera **Interior** ascunde exteriorul și roțile pentru a expune cockpitul și afișează un jucător de referință; opțiunea **Contacte** marchează exact mâinile (verde) și picioarele (portocaliu), calculate de aceeași IK ca în mod. Legătura `?view=interior` deschide direct cockpitul.

Pentru preview live, rulează `python3 tools/vehicleuke_preview_server.py` din rădăcina repository-ului și deschide `http://localhost:4173`. Serverul urmărește sursele Rust și regenerează modelul; pagina se actualizează singur și păstrează camera și controalele. Dacă `rustc` nu este în `PATH`, folosește `--rustc /cale/către/rustc`. Fără server, preview-ul rămâne complet offline.

`model.js` este generat din aceeași geometrie Rust ca rendererul nativ. `car.obj`, `car.mtl`, `collision.obj` și `textures/` sunt exporturi ale aceleiași geometrie. Ține fișierele împreună când copiezi preview-ul.
