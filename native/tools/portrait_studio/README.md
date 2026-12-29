# portrait-studio

Motore di ritratti di GeoNexus: dipinge a olio persone **inventate** partendo
solo da numeri. Nessuna foto, nessun modello 3D, nessun modello IA, nessuna dipendenza.
È uno strumento di sviluppo: non entra nell'eseguibile del gioco.

Da `native/`:

```powershell
python tools/generate_portraits.py
```

Anteprima di un solo volto, più grande e fuori dal gioco (cartella a scelta):

```powershell
python tools/generate_portraits.py --only it_premier --size 1024 --out D:\anteprime
```

| File | Contenuto |
|---|---|
| `../generate_portraits.py` | I 63 profili: età, carnagione, capelli, barba, abito, forma del viso |
| `src/body.rs` | Testa, occhi, orecchie, collo, abiti e occhiali come superfici matematiche, in centimetri |
| `src/hair.rs` | Capelli, barba, sopracciglia e ciglia, un filo alla volta |
| `src/render.rs` | Luci da studio, pelle con diffusione della luce, iride, tessuti, finitura |
| `src/paint.rs` | Pittura a olio: palette, pennellate dal largo al fine, spessore del colore, tela |
| `src/math.rs` | Vettori, forme di base, rumore |

Con `--clean` si ottiene il volto senza la mano a olio. Per cambiare lo stile di
tutti i ritratti si tocca solo `paint.rs`: `grade` per i colori, `layers` per i pennelli.

Stesso profilo, stessa immagine: il risultato non cambia fra un lancio e l'altro.

## Ritocco finale esterno (facoltativo)

Per passare un ritratto in un editor di immagini, esportalo a 1024 px con `--out`,
ritoccalo e salvalo 512×512 in `assets/portraits_hd/`. Attenzione: rilanciare il
generatore senza `--only` sovrascrive i ritocchi. Il volto deve restare inventato.
