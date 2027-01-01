# Films et fichiers pour d’autres programmes

Écrire le film de la platine qui tourne, traverser la roche, ou échanger des orientations avec les programmes d’EBSD.

## `save_turn`

Tourne la platine et écrit ce que montre l’oculaire : `.webp`, léger ; `.gif`, qui s’ouvre partout ; `.png`, exact et lourd ; `.mp4`, un film, qui demande `pip install "raylith[mp4]"`.

```{call} save_turn
path (str | Path): Nom du fichier à écrire. Sa terminaison choisit le format.
section (ThinSection): La lame à mesurer ou à montrer.
mode (str): `"ppl"`, lumière naturelle ; `"xpl"`, lumière polarisée ; `"rl"`, lumière réfléchie.
step_deg (float, °): Angle entre deux images.
turn_deg (float, °): Angle du tour entier.
frame_ms (int, ms): Combien de temps reste chaque image.
turn_image (bool): Tourne la roche dans un champ rond, comme au microscope. Avec `False`, elle reste immobile et seules ses couleurs changent.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
quality (int): Qualité de la compression, de 1 à 100.
view (any): D’autres arguments de `ThinSection.image`.
```

```{run}
import raylith

section = raylith.Rock("gabbro").cut(400, 400, pixel_um=6, seed=1)
raylith.save_turn("gabbro.webp", section, step_deg=15)
```

Le film a une image tous les 15°. Chaque cristal s’éteint quatre fois en un tour complet.

## `save_dive`

Traverse la roche, lame après lame, et écrit le film. Les grains arrivent, grandissent, diminuent et s’en vont. Chaque image est une vraie coupe de la même roche.

```{call} save_dive
path (str | Path): Nom du fichier à écrire. Sa terminaison choisit le format.
section (ThinSection): La lame à mesurer ou à montrer.
mode (str): `"ppl"`, `"xpl"`, `"rl"` ; ou `"mineral"` et `"scan"`, plusieurs fois plus rapides.
direction (str): `"top"` descend ; `"front"` et `"side"` coupent les autres faces.
length_um (float | None, µm): Longueur du trajet. `None` prend 400, ou moins s’il y a moins de roche.
step_um (float, µm): Distance entre deux lames.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
frame_ms (int, ms): Combien de temps reste chaque image.
back (bool): Revient au départ, pour tourner sans saut.
stage_deg (float, °): Angle de la platine.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
colors (dict | None): Couleurs à changer, par minéral : `{"quartz": "#3d6fb6"}`.
quality (int): Qualité de la compression, de 1 à 100.
view (any): D’autres arguments de `ThinSection.image`.
```

```{run}
:images: dive_0.png = la première image; dive_2.png = 100 µm plus bas; dive_4.png = encore 100 µm plus bas
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(300, 300, pixel_um=10, seed=1)
raylith.save_dive("granite.webp", section, mode="mineral", length_um=300, step_um=50)

with Image.open("granite.webp") as film:
    print(film.n_frames, "images")
    for k in (0, 2, 4):
        film.seek(k)
        film.convert("RGB").save(f"dive_{k}.png")
```

Chaque couleur est un minéral. D’une image à l’autre, les grains grandissent, diminuent ou disparaissent, car la coupe descend. Avec `back=True`, le film remonte ensuite.

## `save_ebsd`

Écrit l’orientation des cristaux dans un fichier `.ctf`, le format des programmes d’EBSD.

```{call} save_ebsd
path (str | Path): Nom du fichier `.ctf` à écrire.
section (ThinSection): La lame à mesurer ou à montrer.
every (int): Un point tous les tant de pixels.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(200, 200, pixel_um=20, seed=1)
raylith.save_ebsd("quartzite.ctf", section)

for line in open("quartzite.ctf").read().splitlines()[:6]:
    print(line)
```

Le fichier est un texte que lisent les programmes d’EBSD : d’abord la taille de la carte, puis une ligne pour chaque point.

## `read_ebsd`

Des orientations mesurées sur une vraie roche, prêtes pour la clé `lattice` d’une recette. La linéation doit être le long de x, et la foliation en travers de y.

```{call} read_ebsd
path (str | Path): Où est le fichier.
phase (str | int): Nom du minéral dans le fichier, ou son numéro.
most (int): Nombre de points à garder, au plus.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(200, 200, pixel_um=20, seed=1)
raylith.save_ebsd("quartzite.ctf", section)
measured = raylith.read_ebsd("quartzite.ctf", "Quartz", most=200)
print(len(measured), "orientations")
```

Ces 200 orientations peuvent aller telles quelles dans la clé `lattice` d’une recette.

## `euler_to_quaternion`

Trois angles d’Euler, en degrés, vers un quaternion `w, x, y, z`. Elle prend un cristal ou une carte entière.

```{call} euler_to_quaternion
euler_deg (array, °): Des angles ; la dernière dimension contient 3 nombres.
```

```{run}
import raylith

print(raylith.euler_to_quaternion((30, 45, 0)).round(3))
```

Le premier nombre, w, dit de combien le cristal est tourné ; les trois autres, x, y et z, autour de quelle direction.

## `quaternion_to_euler`

Le chemin inverse.

```{call} quaternion_to_euler
quaternion (array): Des quaternions ; la dernière dimension contient 4 nombres.
```

```{run}
import raylith

turn = raylith.euler_to_quaternion((30, 45, 0))
print(raylith.quaternion_to_euler(turn).round())
```

On retrouve les trois angles du départ.

## `flip_y`

Les mêmes cristaux pour un programme où y monte, comme MTEX. Dans Raylith, y descend, comme dans les images. Elle marche dans les deux sens.

```{call} flip_y
quaternion (array): Des quaternions `w, x, y, z`.
```

```{run}
import raylith

turn = raylith.euler_to_quaternion((30, 45, 0))
print(raylith.flip_y(turn).round(3))
print(raylith.flip_y(raylith.flip_y(turn)).round(3))
```

La première ligne est pour MTEX. Retourné deux fois, le cristal revient comme avant, au signe près des quatre nombres ensemble, ce qui ne change rien.
