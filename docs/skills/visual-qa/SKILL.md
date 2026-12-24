---
name: visual-qa
description: "Run the native GeoNexus game, exercise UI/map/globe/save scenarios and capture evidence screenshots in docs/. Use for visual or audio verification of native changes; never claim Nicholas's final acceptance."
---

# Verifica visiva e manuale (QA nativo)

## Quando usarla

Dopo modifiche visibili a UI, mappa, globo, camera, label, modali, salvataggi,
audio o impostazioni; per riprodurre un difetto prima di correggerlo; per preparare
evidenza a supporto della verifica di Nicholas.

## Procedura

1. Compila e avvia:
   - debug: `cd native; cargo run`
   - oppure EXE release: `cargo build --release --locked` e avvia
     `native/target/release/geonexus-native.exe`.
2. Segui uno scenario ripetibile e descrivilo con i passi esatti:
   - schermata iniziale → scegli nazione (es. Italia 380) → Inizia;
   - tab rail: Stato, Governo, Economia, Energia, Politica, Mondo, Guerra,
     Intelligence, Notizie;
   - mappa/globo: cambio vista, zoom, pan, hover provincia, click nazione estera,
     tooltip;
   - modali: Pausa, Salva/Carica (salva uno slot e ricaricalo), Impostazioni,
     crisi/evento;
   - clock: Pausa/1x/2x/4x/8x e passi manuali.
3. Cattura screenshot in `docs/` con nome descrittivo (`rust-<cosa>-AAAA-MM-GG.png`)
   e cita il percorso nel report.
4. Annota separatamente:
   - **osservato** (cosa si vede, con screenshot/stato);
   - **atteso** (dal web/spec/track);
   - **non testato** (es. audio su device reale, monitor con DPI diversi, fullscreen
     esclusivo).
5. Per l'audio: avvia con un device disponibile, prova toggle mute/volume e SFX da
   menu/pulsanti; se non c'è device, dichiaralo e non dire che è verificato.
6. Chiudi il processo avviato a mano; non lasciare EXE appesi.

## Limiti e regole

- Nessun test automatico di UI/rendering: lo screenshot è evidenza, non sostituisce
  la dichiarazione di Nicholas.
- "Verificato a vista" e "fatto" li dichiara Nicholas; tu riporti solo ciò che hai
  osservato in questa sessione.
- Non toccare `native/src/audio.rs` o file di altri agenti mentre svolgi QA;
  riproduci e documenta.
- Non committare screenshot non richiesti o enormi; usa `docs/` come da convenzione.
