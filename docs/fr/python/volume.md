# La roche en trois dimensions

Raylith connaît la roche autour de la lame. Il peut la montrer, la couper ailleurs, ou la donner comme la voit un scanner.

## `ThinSection.across`

La même roche, coupée dans une autre direction. Les grains sont les mêmes, avec les mêmes numéros.

```{call} ThinSection.across
directions (str | tuple | list): `"front"`, `"side"`, ou `(inclinaison, vers)` en degrés. Une liste donne une lame pour chacune.
through_um (tuple | None, µm): Un point où passe la nouvelle lame. `None` prend le milieu.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
width (int | None): Largeur de la nouvelle image. `None` prend la plus grande.
height (int | None): Sa hauteur.
```

## `ThinSection.volume`

La roche autour de la lame en petits cubes : pour chacun, son minéral et le numéro de son grain.

```{call} ThinSection.volume
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
step_um (float | None, µm): Côté d’un cube. `None` prend 1/200 du plus grand côté.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
most_cubes (int): Refuse plus de cubes que ce nombre, pour épargner la mémoire.
```

```{run}
import raylith

section = raylith.Rock("sandstone").cut(300, 300, pixel_um=5, seed=1)
block = section.volume(depth_um=600, step_um=15)

print(block["mineral"].shape, block["step_um"])
```

## `ThinSection.solid`

Les surfaces des grains : un seul grain entier, ou le bloc de roche autour de la lame.

```{call} ThinSection.solid
grain (int | None): Numéro du grain, dans `grain_map`. `None` prend tout le bloc.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
points (int): Points le long du plus grand côté : plus il y en a, plus les détails sont fins.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
cubes (int): Donne aussi l’intérieur, avec ce nombre de cubes le long du plus grand côté. 0 le laisse de côté.
```

## `save_solid`

Écrit la roche en trois dimensions : `.html`, une page que l’on tourne à la souris ; `.glb` pour Blender et la plupart des logiciels 3D ; `.vtp` pour ParaView.

```{call} save_solid
path (str | Path): Nom du fichier à écrire. Sa terminaison choisit le format.
section (ThinSection): La lame à mesurer ou à montrer.
grain (int | None): Numéro d’un seul grain. `None` écrit tout le bloc.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
points (int): Points le long du plus grand côté : plus il y en a, plus les détails sont fins.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
saw_points (int): Finesse de l’intérieur sous la scie de la page. 0 donne une page plus légère, sans elle.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
colors (dict | None): Couleurs à changer, par minéral : `{"quartz": "#3d6fb6"}`.
picture_px (int): Plus grand côté des images de la lame, dans la page.
picture_quality (int): Leur qualité, de 1 à 100.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(300, 300, pixel_um=10, seed=1)
raylith.save_solid("granite.html", section)
```

## `save_volume`

Écrit les petits cubes de `ThinSection.volume` : `.npz` pour Python, `.vti` pour ParaView, `.tif` pour Fiji.

```{call} save_volume
path (str | Path): Nom du fichier à écrire. Sa terminaison choisit le format.
section (ThinSection): La lame à mesurer ou à montrer.
kind (str): Pour un `.tif` : `"mineral"` ou `"grain"`.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
step_um (float | None, µm): Côté d’un cube. `None` prend 1/200 du plus grand côté.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
most_cubes (int): Refuse plus de cubes que ce nombre, pour épargner la mémoire.
```

## `scan`

La roche comme la voit un scanner à rayons X (micro-CT) : en gris, plus clair là où elle arrête plus de rayons, avec la vérité pour chaque cube. Les défauts du scanner sont des estimations, à régler sur le vôtre.

```{call} scan
section (ThinSection): La lame à mesurer ou à montrer.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
step_um (float | None, µm): Côté d’un cube. `None` prend 1/200 du plus grand côté.
energy_kev (float, keV): Une seule énergie, pour celles du tube.
blur (float): Flou, en cubes.
noise (float): Bruit, en part du gris moyen.
rings (float): Cercles laissés par des détecteurs inégaux, dans la même part.
cupping (float): De combien le milieu est plus sombre que les bords.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
attenuation_per_cm (dict | None): Remplace ce qu’arrêtent certains minéraux : `{"garnet": 3.1}`.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
most_cubes (int): Refuse plus de cubes que ce nombre, pour épargner la mémoire.
```

```{run}
:images: slide.png = la lame, en lumière naturelle; scan.png = la même roche dans le scanner
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("sandstone").cut(300, 300, pixel_um=5, seed=1)
grey = raylith.scan(section, depth_um=300, step_um=5)["grey"]

layer = grey[len(grey) // 2]
low, high = np.percentile(layer, (1, 99))
Image.fromarray((255 * np.clip((layer - low) / (high - low), 0, 1)).astype(np.uint8)).save("scan.png")
Image.fromarray(section.image("ppl")).save("slide.png")
```

## `save_scan`

Écrit ce que donne `scan` : `.tif`, des images grises de 16 bits ; `.npz`, avec la vérité.

```{call} save_scan
path (str | Path): Nom du fichier à écrire. Sa terminaison choisit le format.
section (ThinSection): La lame à mesurer ou à montrer.
black (float | None): Atténuation qui devient noire. `None` garde tout.
white (float | None): Atténuation qui devient blanche.
options (any): Les paramètres de `scan`.
```

## `attenuation`

Part des rayons X qu’un minéral arrête, par centimètre, à une énergie de 10 à 200 keV. Elle vient des tables du NIST.

```{call} attenuation
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
energy_kev (float, keV): Énergie des rayons X.
composition (float | None): Place dans une solution solide, comme 0.3 pour An30. `None` prend l’habituelle.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

## `density`

Densité d’un minéral, en g/cm³, d’après sa formule et sa maille.

```{call} density
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
composition (float | None): Place dans une solution solide, comme 0.3 pour An30. `None` prend l’habituelle.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

```{run}
import raylith

for name in ("quartz", "biotite", "garnet"):
    print(f"{name:8} {raylith.density(name):.2f} g/cm3   {raylith.attenuation(name):.2f} per cm")
```
