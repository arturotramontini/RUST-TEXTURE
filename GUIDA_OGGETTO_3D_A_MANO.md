# Guida pratica: costruire "a mano" un oggetto 3D texturizzato

Questa guida riassume gli step basilari per capire e costruire da zero un oggetto 3D con texture PNG (usabile sia in `RUST-TEXTURE` sia in altri programmi come `RUST-JOYSTICK`, Blender o Godot).

Come esempio minimo già pronto e leggibile riga per riga puoi aprire la cartella `objects/tubo_gas_semplice/` (appena **38 vertici e 32 triangoli**).

---

## I 6 step basilari

### 1. Scegli sistema di coordinate e punto di aggancio (`pivot`)
Prima di scrivere un solo numero, decidi dov'è l'origine `(0, 0, 0)` e in che direzione guarda l'oggetto:
- **Sistema a mano destra**: `+X` destra, `+Y` alto, `+Z` fronte / direzione di sparo.
- **Pivot**: per un tubo/cannone (es. in `RUST-JOYSTICK`), mettere il pivot `(0, 0, 0)` al centro della base posteriore rende facilissimo ruotarlo e farlo puntare lungo `+Z` fino alla bocca `muzzle = (0, 0, lunghezza)`.

### 2. Definisci i vertici (`v x y z`) — i "punti" nello spazio
Un semplice tubo a `N` lati (es. `N = 8`, un prisma ottagonale) richiede solo **2 anelli di punti** e **2 centri**:
- **Anello dietro (`z = 0`)**: per `i = 0..N`, angolo `θ = (i / N) · 2π`, punto `(r · cos θ, r · sin θ, 0)`
- **Anello davanti (`z = L`)**: stessi `x, y`, con `z = L`
- **Centri dei tappi**: `(0, 0, 0)` dietro e `(0, 0, L)` davanti.

### 3. Collega i vertici in triangoli (`f a b c`) con ordine antiorario (CCW)
La GPU disegna **solo triangoli**:
- Ogni faccia rettangolare della parete del tubo si divide in **2 triangoli** (`(a, b, c)` e `(a, c, d)`).
- Ogni tappo circolare è un **ventaglio di `N` triangoli** che partono dal punto centrale.
- **Regola d'oro (winding CCW)**: guardando la faccia **dall'esterno**, i 3 vertici devono girare in senso **antiorario**. Se girano in senso orario, il back-face culling della GPU considera la faccia "dietro" e la nasconde.

### 4. Assegna le normali (`vn nx ny nz`) — servono per la luce
La normale è un vettore di lunghezza `1` perpendicolare alla superficie, rivolto verso l'esterno:
- **Parete del tubo**: `(cos θ, sin θ, 0)` (punta radialmente fuori)
- **Tappo posteriore**: `(0, 0, -1)`
- **Bocca anteriore**: `(0, 0, +1)`

### 5. Mappa ogni vertice sul PNG (`vt u v`) — le coordinate UV
Il file `texture.png` viene visto come un quadrato con coordinate normalizzate da `0.0` a `1.0`:
- `u` = posizione orizzontale sul PNG (`0.0` sinistra → `1.0` destra)
- `v` = posizione verticale sul PNG

Immagina di tagliare la parete del tubo lungo un lato e stenderla piatta sul PNG (come un'etichetta):
- In `tubo_gas_semplice`:
  - **Metà sinistra del PNG (`u ∈ [0.04..0.46]`)** → parete del tubo (`u` gira attorno al tubo, `v` va dal retro alla punta)
  - **Quadrante Alto-Destra** → disco del tappo posteriore
  - **Quadrante Basso-Destra** → disco della bocca anteriore (dipinto con foro nero centrale per simulare il tubo cavo senza aggiungere triangoli!)

> **Attenzione alla convenzione V tra OBJ e `wgpu`/PNG**:
> - Nei file PNG e in `wgpu`, `v = 0.0` è in **alto** e `v = 1.0` è in **basso**.
> - Nello standard Wavefront `.obj`, `v = 0.0` è in **basso** e `v = 1.0` è in **alto**.
> - Quando leggi `vt u v_obj` da un file `.obj` in `wgpu`, basta convertire: `v_wgpu = 1.0 - v_obj`.

### 6. Raccogli i 4 file essenziali nella cartella dell'oggetto
Ogni cartella dentro `objects/<nome_oggetto>/` è completamente autonoma e copiabile in qualsiasi altro progetto:

| File | Ruolo |
| :--- | :--- |
| `mesh.obj` | Vertici `v`, coordinate UV `vt`, normali `vn`, gruppi `g` e triangoli `f v/vt/vn` |
| `material.mtl` | Materiale Wavefront collegato tramite percorso relativo a `map_Kd texture.png` |
| `texture.png` | Immagine RGBA della texture (modificabile con qualsiasi editor di immagini) |
| `object.json` | Metadati JSON (`bounds`, parti, sistema di coordinate e punti di aggancio `pivot`, `muzzle`, `aim_dir`) |

---

## Mini-esempio di sintassi `mesh.obj` (1 solo triangolo)

```obj
mtllib material.mtl
o esempio_minimo

# 3 vertici nello spazio (x y z)
v 0.0 0.0 0.0
v 1.0 0.0 0.0
v 0.0 1.0 0.0

# 3 coordinate UV sul PNG (u v_obj, con v_obj=0 in basso)
vt 0.0 0.0
vt 1.0 0.0
vt 0.0 1.0

# 1 normale rivolta verso +Z
vn 0.0 0.0 1.0

usemtl main
g faccia_frontale
# Indici 1-based nel formato posizione/uv/normale
f 1/1/1 2/2/1 3/3/1
```

---

## Esercizio rapido consigliato in `RUST-TEXTURE`
1. Apri `objects/tubo_gas_semplice/mesh.obj` con un editor di testo per vedere come sono scritti i 32 triangoli.
2. Apri `objects/tubo_gas_semplice/texture.png` (es. con Anteprima, GIMP o Aseprite) e disegna una riga o un simbolo sopra la fascia gialla.
3. In `RUST-TEXTURE`, clicca **`Carica`** accanto a `tubo_gas_semplice` nella sezione **Oggetti 3D salvati** per vedere subito la tua modifica sul solido 3D.
4. Per vedere il codice Rust che genera questo cilindro in modo elementare, guarda la funzione `build_gas_pipe` in `src/mesh.rs`.
