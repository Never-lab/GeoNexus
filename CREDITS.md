# Crediti e provenienza degli asset — GeoNexus 2026

**Italiano** · [English](README.en.md)

## Identità dei contenuti

GeoNexus 2026 utilizza un'ambientazione geopolitica ambientata nel 2026 con **leader e partiti fittizi** (nessuna persona reale né somiglianza voluta). Lo stile artistico segue la direzione unica **War Room 2026** illustrata ([docs/ART-DIRECTION.md](docs/ART-DIRECTION.md)).

## Dichiarazione contenuti generati con AI

In conformità con le linee guida di trasparenza per la pubblicazione (incluso Steam):

- **Ritratti dei leader e dei ministri** (`native/assets/portraits_hd/`): generati in modo sintetico/AI con identità interamente fittizie e senza riferimento a persone reali.
- **Illustrazioni editoriali, banner e card** (`native/assets/art_hd/`, `native/assets/art_rgba/`): asset grafici originali/sintetici creati appositamente per il linguaggio War Room 2026 (vedi anche `native/assets/art_hd/CREDITS.md` per i dettagli dei singoli file).
- **Audio e musica** (`native/src/audio.rs`): interamente **sintetizzati proceduralmente** a runtime in Rust, senza campioni di terze parti.
- **Modelli 3D e shader** (`native/assets/models/`, `native/src/shaders/`): creati nel repository tramite pipeline CAD/Python/Blender/WGSL.

## Dati geografici

- **Confini, regioni, fiumi e laghi**: [Natural Earth](https://www.naturalearthdata.com/), pubblico dominio ([condizioni d'uso](https://www.naturalearthdata.com/about/terms-of-use/)). Fiumi e laghi (`native/assets/rivers_lakes.bin`) vengono da `ne_10m_rivers_lake_centerlines` e `ne_10m_lakes`, versione 5.0.0; `native/tools/build_rivers.py` ne controlla l'impronta SHA-256 e li semplifica.

## Font e librerie

- **Inter** e **Noto Serif** (embedded in `native/assets/fonts/`): licenza SIL Open Font License (OFL).
- **Rust / Bevy / egui**: vedi [docs/DEPENDENCIES.md](docs/DEPENDENCIES.md) e `native/deny.toml` per elenco completo e verifica licenze.
