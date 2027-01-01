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

## `save_ebsd`

Écrit l’orientation des cristaux dans un fichier `.ctf`, le format des programmes d’EBSD.

```{call} save_ebsd
path (str | Path): Nom du fichier `.ctf` à écrire.
section (ThinSection): La lame à mesurer ou à montrer.
every (int): Un point tous les tant de pixels.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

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

## `euler_to_quaternion`

Trois angles d’Euler, en degrés, vers un quaternion `w, x, y, z`. Elle prend un cristal ou une carte entière.

```{call} euler_to_quaternion
euler_deg (array, °): Des angles ; la dernière dimension contient 3 nombres.
```

## `quaternion_to_euler`

Le chemin inverse.

```{call} quaternion_to_euler
quaternion (array): Des quaternions ; la dernière dimension contient 4 nombres.
```

## `flip_y`

Les mêmes cristaux pour un programme où y monte, comme MTEX. Dans Raylith, y descend, comme dans les images. Elle marche dans les deux sens.

```{call} flip_y
quaternion (array): Des quaternions `w, x, y, z`.
```
