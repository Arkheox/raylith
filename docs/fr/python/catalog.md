# Catalog : les minéraux

Ce que Raylith sait de chaque minéral, et l’aspect d’un cristal seul, sans roche autour.

## `minerals`

Les noms des minéraux que Raylith connaît.

```{call} minerals
```

```{run}
import raylith

print(len(raylith.minerals()), raylith.minerals()[:6])
```

## `Catalog`

Le catalogue de minéraux, le vôtre ou celui de Raylith. `changes` ne contient que ce qui change.

```{call} Catalog
path (str | Path | None): Un catalogue dans un fichier. `None` prend celui de Raylith.
changes (dict | None): Ce qui change, par minéral : `{"biotite": {"crystal": {"fractures": 0.2}}}`.
```

## `Catalog.names`

Les noms de ses minéraux.

```{call} Catalog.names
```

## `Catalog.entry`

Tout ce que le catalogue contient sur un minéral.

```{call} Catalog.entry
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
```

## `Catalog.indices`

Les trois indices de réfraction d’un minéral, X, Y et Z, à une longueur d’onde.

```{call} Catalog.indices
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
composition (float | None): Place dans une solution solide, comme 0.3 pour An30. `None` prend l’habituelle.
wavelength_nm (float, nm): Couleur de la lumière, par sa longueur d’onde.
```

```{run}
import raylith

catalog = raylith.Catalog()
x, y, z = catalog.indices("olivine", 0.9)
print(f"olivine Fo90: {x:.3f} {y:.3f} {z:.3f}, birefringence {z - x:.3f}")
```

## `Catalog.section`

Les deux indices d’un cristal coupé dans une direction donnée, et l’angle du plus lent : `(rapide, lent, angle)`.

```{call} Catalog.section
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): Comment le cristal est tourné : trois angles d’Euler, appliqués à ses axes d’indices X, Y et Z. Avec `(0, 0, 0)`, on regarde le long de Z ; avec `(0, 90, 0)`, le long de Y ; avec `(0, 90, 90)`, le long de X.
composition (float | None): Place dans une solution solide, comme 0.3 pour An30. `None` prend l’habituelle.
wavelength_nm (float, nm): Couleur de la lumière, par sa longueur d’onde.
```

## `Catalog.colors`

Les couleurs d’un cristal, une pour chaque angle de la platine : rouge, vert et bleu, de 0 à 1.

```{call} Catalog.colors
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): Comment le cristal est tourné : trois angles d’Euler, appliqués à ses axes d’indices X, Y et Z. Avec `(0, 0, 0)`, on regarde le long de Z ; avec `(0, 90, 0)`, le long de Y ; avec `(0, 90, 90)`, le long de X.
stage_deg (list[float], °): Angles de la platine.
thickness_um (float, µm): Épaisseur de la lame.
mode (str): `"ppl"`, lumière naturelle ; `"xpl"`, lumière polarisée ; `"rl"`, lumière réfléchie.
composition (float | None): Place dans une solution solide, comme 0.3 pour An30. `None` prend l’habituelle.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin.
analyzer_offset_deg (float, °): De combien les polariseurs s’écartent du croisement exact.
```

```{run}
:images: biotite.png = la biotite de 0 à 180° : lumière naturelle en haut, polarisée en bas
import numpy as np
import raylith
from PIL import Image

catalog = raylith.Catalog()
angles = list(range(0, 181, 5))
rows = [catalog.colors("biotite", (0, 90, 0), angles, mode=mode) for mode in ("ppl", "xpl")]
strip = (255 * np.clip(np.array(rows), 0, 1)).astype(np.uint8)
Image.fromarray(strip).resize((740, 160), Image.NEAREST).save("biotite.png")
```

## `Catalog.interference_figure`

La figure d’interférence d’un cristal seul, tourné comme vous voulez.

```{call} Catalog.interference_figure
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): Comment le cristal est tourné : trois angles d’Euler, appliqués à ses axes d’indices X, Y et Z. Avec `(0, 0, 0)`, on regarde le long de Z ; avec `(0, 90, 0)`, le long de Y ; avec `(0, 90, 90)`, le long de X.
stage_deg (float, °): Angle de la platine.
thickness_um (float, µm): Épaisseur de la lame.
composition (float | None): Place dans une solution solide, comme 0.3 pour An30. `None` prend l’habituelle.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin.
aperture (float): Ouverture de l’objectif, vue au bord du disque.
size_px (int): Côté de l’image, en pixels.
exposure (float | None): Luminosité. `None` prend celle qui convient au mode.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
bits (int): 8 ou 16 bits pour chaque couleur.
```

```{run}
:images: calcite.png = la calcite, uniaxe; muscovite.png = la muscovite, biaxe, vue le long de X
import raylith
from PIL import Image

catalog = raylith.Catalog()
Image.fromarray(catalog.interference_figure("calcite", (0, 0, 0), size_px=300)).save("calcite.png")
Image.fromarray(catalog.interference_figure("muscovite", (0, 90, 90), 45, size_px=300)).save("muscovite.png")
```

## `Catalog.reflected_color`

La couleur d’un minéral en lumière réfléchie : rouge, vert et bleu, de 0 à 1.

```{call} Catalog.reflected_color
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
```

## `michel_levy`

L’échelle de Michel-Lévy : les couleurs de la lumière polarisée, de gauche à droite quand le retard grandit. Elle donne des octets, trois par pixel.

```{call} michel_levy
width (int): Largeur de l’image, en pixels.
height (int): Hauteur de l’image, en pixels.
max_retardation_nm (float, nm): Retard au bord droit.
```

```{run}
:images: chart.png = de 0 à 2200 nm
import raylith
from PIL import Image

Image.frombytes("RGB", (740, 90), raylith.michel_levy(740, 90)).save("chart.png")
```

## `conoscopy.figures`

Les figures d’interférence de quelques grains d’une lame, choisis comme au microscope : à l’endroit du grain le plus loin de ses contacts.

```{call} conoscopy.figures
section (ThinSection): La lame à mesurer ou à montrer.
per_mineral (int): Nombre de grains de chaque minéral, au plus.
minerals (list[str]): Seulement ceux-là. Vide : tous, sauf les opaques et les isotropes.
pick (str): `"random"`, au hasard, `"largest"`, les plus grands, ou `"optic_axis"`, ceux dont un axe est le plus près de la lumière.
least_um (float, µm): Laisse de côté les grains où un disque de cette largeur n’entre pas.
least_purity (float): Part de l’épaisseur qui doit appartenir au grain.
stage_deg (float, °): Angle de la platine.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin.
aperture (float): Ouverture de l’objectif, vue au bord du disque.
size_px (int): Côté de l’image, en pixels.
exposure (float | None): Luminosité. `None` prend celle qui convient au mode.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
bits (int): 8 ou 16 bits pour chaque couleur.
```

## `conoscopy.Figure`

Une figure : son `image`, et dans `truth` ce qu’elle doit montrer, comme la classe optique, le signe et 2V.

```{call} conoscopy.Figure
image (array): L’image.
truth (dict): Ce qu’elle doit montrer.
```
