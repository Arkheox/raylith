# ThinSection : regarder une lame

Une `ThinSection` est une lame sur la platine du microscope. `Rock.cut` en donne une.

## `ThinSection.image`

L’image vue au microscope : un tableau de hauteur, largeur et 3 couleurs. La roche reste immobile pendant que les polariseurs tournent : les images à plusieurs angles se posent donc exactement les unes sur les autres.

```{call} ThinSection.image
mode (str): `"ppl"`, lumière naturelle ; `"xpl"`, lumière polarisée ; `"rl"`, lumière réfléchie.
stage_deg (float, °): Angle de la platine.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin, dont le retard grandit d’un bord à l’autre.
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

La même roche, trois fois. La lame rouge change les gris en jaune ou en bleu, selon la direction de chaque cristal.

## `ThinSection.interference_figure`

La figure d’interférence du grain situé à un pixel, entre polariseurs croisés en lumière convergente (conoscopie). Raylith refuse un pixel sans cristal transparent. Il prend la composition moyenne du grain.

```{call} ThinSection.interference_figure
column (int): Colonne du pixel, à partir de la gauche.
row (int): Ligne du pixel, à partir du haut.
stage_deg (float, °): Angle de la platine.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin, dont le retard grandit d’un bord à l’autre.
aperture (float): Ouverture de l’objectif, vue au bord du disque.
size_px (int): Côté de l’image, en pixels.
exposure (float | None): Luminosité. `None` prend celle qui convient au mode.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
bits (int): 8 ou 16 bits pour chaque couleur.
```

```{run}
:images: marble.png = la lame, en lumière polarisée; figure.png = la figure d’un cristal, en bas à gauche
import raylith
from PIL import Image

section = raylith.Rock("marble").cut(480, 360, pixel_um=8, seed=1)
Image.fromarray(section.image("xpl", stage_deg=20)).save("marble.png")
Image.fromarray(section.interference_figure(120, 350)).save("figure.png")
```

La croix sombre et les anneaux de couleur sont centrés sur l’axe optique. Ici, il est à gauche du milieu : le cristal est coupé un peu en biais.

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
print(section.minerals[section.mineral_map()[300, 400]])
for name in ("optic_class", "optic_sign", "two_v_deg"):
    print(name, crystal[name])
Image.fromarray(section.interference_figure(400, 300)).save("figure.png")
Image.fromarray(section.interference_figure(400, 300, 45)).save("figure_45.png")
```

Le nom du minéral, puis sa classe optique (`uniaxial`, un seul axe optique), son signe (`positive`), et 2V, l’angle entre les deux axes optiques. Le quartz n’a qu’un axe : 2V vaut donc `None`, rien.

## `Camera`

Ce que l’instrument ajoute à l’image idéale. On la donne à `ThinSection.image` avec `camera=`.

```{call} Camera
blur_um (float, µm): Flou de l’objectif.
noise (float): Bruit du capteur, divisé par la plus grande valeur possible.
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

Du bruit, du flou, des coins sombres et une teinte jaune : un programme entraîné sur de telles images est moins surpris par un vrai microscope.

## `Camera.replace`

Le même appareil avec quelques valeurs changées.

```{call} Camera.replace
changes (any): Des valeurs à changer, comme `noise=0`.
```

```{run}
import raylith

camera = raylith.Camera()
clean = camera.replace(noise=0)
print(camera.noise, clean.noise, clean.blur_um)
```

Le bruit a disparu, et le flou n’a pas changé.

## `Camera.to_dict`

Ses valeurs sous forme de dictionnaire, pour les garder à côté d’une image.

```{call} Camera.to_dict
```

```{run}
import raylith

print(raylith.Camera().to_dict())
```

Ce sont les valeurs de l’appareil habituel. `None` veut dire que rien n’est réglé : l’appareil garde alors tout le détail que permettent les pixels.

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

```{run}
:images: usual.png = les couleurs habituelles; mine.png = la même carte, avec le quartz en blanc
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
usual = raylith.color_map(section, "mineral", legend=False)
mine = raylith.color_map(section, "mineral", colors={"quartz": "#ffffff"}, legend=False)

Image.fromarray(usual).save("usual.png")
Image.fromarray(mine).save("mine.png")
```

Seule la couleur demandée change. Sans `legend=False`, Raylith écrit sous la carte le sens de chaque couleur, en anglais.
