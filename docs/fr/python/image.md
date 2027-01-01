# ThinSection : regarder une lame

Une `ThinSection` est une lame sur la platine du microscope. `Rock.cut` en donne une.

## `ThinSection.image`

L’image vue au microscope : un tableau de hauteur, largeur et 3 couleurs. La roche reste immobile pendant que les polariseurs tournent : les images à plusieurs angles se posent donc exactement les unes sur les autres.

```{call} ThinSection.image
mode (str): `"ppl"`, lumière naturelle ; `"xpl"`, lumière polarisée ; `"rl"`, lumière réfléchie.
stage_deg (float, °): Angle de la platine.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin.
analyzer_offset_deg (float, °): De combien les polariseurs s’écartent du croisement exact.
exposure (float | None): Luminosité. `None` prend celle qui convient au mode.
defocus_um (float, µm): Distance à la meilleure mise au point. Elle montre le relief et les lignes de Becke.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
bits (int): 8 ou 16 bits pour chaque couleur.
```

```{run}
:images: ppl.png = lumière naturelle; xpl.png = lumière polarisée, platine à 30°; plate.png = la même avec la lame rouge
import raylith

section = raylith.Rock("granite").cut(800, 600, pixel_um=5, seed=1)

from PIL import Image

Image.fromarray(section.image("ppl")).save("ppl.png")
Image.fromarray(section.image("xpl", stage_deg=30)).save("xpl.png")
Image.fromarray(section.image("xpl", stage_deg=30, plate_nm=530)).save("plate.png")
```

## `ThinSection.interference_figure`

La figure d’interférence du grain situé à un pixel, entre polariseurs croisés en lumière convergente (conoscopie). Raylith refuse un pixel sans cristal transparent. Il prend la composition moyenne du grain.

```{call} ThinSection.interference_figure
column (int): Colonne du pixel, à partir de la gauche.
row (int): Ligne du pixel, à partir du haut.
stage_deg (float, °): Angle de la platine.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin.
aperture (float): Ouverture de l’objectif, vue au bord du disque.
size_px (int): Côté de l’image, en pixels.
exposure (float | None): Luminosité. `None` prend celle qui convient au mode.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
bits (int): 8 ou 16 bits pour chaque couleur.
```

## `ThinSection.crystal`

Ce qu’est le cristal transparent situé à un pixel : indices de réfraction, classe et signe optiques, angle 2V, direction des axes optiques. `None` dans un pore, dans du verre et dans un minéral opaque.

```{call} ThinSection.crystal
column (int): Colonne du pixel, à partir de la gauche.
row (int): Ligne du pixel, à partir du haut.
```

```{run}
:images: figure.png = la figure de ce cristal; figure_45.png = la platine tournée de 45°
import raylith

section = raylith.Rock("granite").cut(800, 600, pixel_um=5, seed=1)

from PIL import Image

crystal = section.crystal(400, 300)
for name in ("mineral", "optic_class", "optic_sign", "two_v_deg"):
    print(name, crystal.get(name))
Image.fromarray(section.interference_figure(400, 300)).save("figure.png")
Image.fromarray(section.interference_figure(400, 300, 45)).save("figure_45.png")
```

## `Camera`

Ce que l’instrument ajoute à l’image idéale. On la donne à `ThinSection.image` avec `camera=`.

```{call} Camera
blur_um (float, µm): Flou de la lentille.
noise (float): Bruit du capteur, en part de la pleine échelle.
vignetting (float): Assombrissement des coins.
tint (tuple[float, float, float]): Couleur d’un champ vide : rouge, vert, bleu.
contrast (float): Au-dessus de 1, les ombres sont plus profondes.
aperture (float | None): Nombre gravé sur l’objectif, comme 0.25 sur un 10x. Il fixe le plus petit détail visible.
condenser (float | None): Ouverture de la lumière sous la lame. `None` remplit l’objectif.
exposed_for (float | None): Ouverture pour laquelle la luminosité a été réglée. `None` la règle de nouveau pour chaque objectif.
seed (int): Numéro du tirage du bruit.
```

```{run}
:images: ideal.png = l’image idéale; poor.png = un vieil appareil
import raylith

section = raylith.Rock("granite").cut(800, 600, pixel_um=5, seed=1)

from PIL import Image

poor = raylith.Camera(blur_um=6, noise=0.04, vignetting=0.5, tint=(1, 0.93, 0.8))
Image.fromarray(section.image("ppl", camera=None)).save("ideal.png")
Image.fromarray(section.image("ppl", camera=poor)).save("poor.png")
```

## `Camera.replace`

Le même appareil avec quelques valeurs changées.

```{call} Camera.replace
changes (any): Des valeurs à changer, comme `noise=0`.
```

## `Camera.to_dict`

Ses valeurs sous forme de dictionnaire, pour les garder à côté d’une image.

```{call} Camera.to_dict
```

## `color_map`

Une carte en couleurs, pour la regarder. Les cartes sont dans [les cartes exactes](maps).

```{call} color_map
section (ThinSection): La lame à mesurer ou à montrer.
name (str): Nom de la carte sans `_map` : `"mineral"` pour `mineral_map`.
colors (dict | None): Couleurs à changer, par minéral : `{"quartz": "#3d6fb6"}`.
low (float | None): Valeur de la première couleur, pour comparer plusieurs lames.
high (float | None): Valeur de la dernière.
legend (bool): Écrit le sens des couleurs sous la carte.
```
