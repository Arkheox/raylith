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

Leur nombre, puis les six premiers.

## `Catalog`

Le catalogue de minéraux, le vôtre ou celui de Raylith. `changes` ne contient que ce qui change.

```{call} Catalog
path (str | Path | None): Un catalogue dans un fichier. `None` prend celui de Raylith.
changes (dict | None): Ce qui change, par minéral : `{"biotite": {"crystal": {"fractures": 0.2}}}`.
```

```{run}
import raylith

mine = raylith.Catalog(changes={"garnet": {"crystal": {"fractures": 0.9}}})
rock = raylith.Rock("granite", catalog=mine)

print(raylith.Catalog().entry("garnet")["crystal"]["fractures"])
print(mine.entry("garnet")["crystal"]["fractures"])
```

Le premier nombre est celui de Raylith, le second le vôtre. Donnez votre catalogue à `Rock`, et les grenats de cette roche seront plus fissurés.

## `Catalog.names`

Les noms de ses minéraux.

```{call} Catalog.names
```

```{run}
import raylith

catalog = raylith.Catalog()
print(len(catalog.names()))
print("garnet" in catalog.names())
```

Combien de minéraux il contient, puis si le grenat en fait partie.

## `Catalog.entry`

Tout ce que le catalogue contient sur un minéral.

```{call} Catalog.entry
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
```

```{run}
import raylith

quartz = raylith.Catalog().entry("quartz")
print(list(quartz))
print(quartz["crystal_system"], quartz["indices"])
```

La première ligne dit ce que l’on sait du quartz : son système cristallin, sa maille, sa formule, ses indices, et d’où vient chaque valeur. La seconde en ouvre deux.

## `Catalog.indices`

Les trois indices de réfraction d’un minéral, X, Y et Z, à une longueur d’onde.

```{call} Catalog.indices
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
composition (float | None): Composition d’un minéral qui peut varier, comme 0.3 pour un plagioclase An30. `None` prend la composition habituelle.
wavelength_nm (float, nm): Couleur de la lumière, par sa longueur d’onde.
```

```{run}
import raylith

catalog = raylith.Catalog()
x, y, z = catalog.indices("olivine", 0.9)
print(f"olivine Fo90: {x:.3f} {y:.3f} {z:.3f}, biréfringence {z - x:.3f}")
```

0.9 est la part de magnésium, que les géologues écrivent Fo90. La biréfringence est la différence entre le plus grand et le plus petit indice.

## `Catalog.section`

Les deux indices d’un cristal coupé dans une direction donnée, et l’angle du plus lent : `(rapide, lent, angle)`.

```{call} Catalog.section
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): Comment le cristal est tourné : trois angles d’Euler, appliqués à ses axes d’indices X, Y et Z. Avec `(0, 0, 0)`, on regarde le long de Z ; avec `(0, 90, 0)`, le long de Y ; avec `(0, 90, 90)`, le long de X.
composition (float | None): Composition d’un minéral qui peut varier, comme 0.3 pour un plagioclase An30. `None` prend la composition habituelle.
wavelength_nm (float, nm): Couleur de la lumière, par sa longueur d’onde.
```

```{run}
import raylith

fast, slow, angle = raylith.Catalog().section("biotite", (0, 90, 0))
print(f"{fast:.3f}  {slow:.3f}  {angle:.0f}°")
print(f"retard : {(slow - fast) * 30_000:.0f} nm")
```

La différence des deux indices, multipliée par l’épaisseur de la lame (30 µm, soit 30 000 nm), donne le retard : la couleur en lumière polarisée.

## `Catalog.colors`

Les couleurs d’un cristal, une pour chaque angle de la platine : rouge, vert et bleu, de 0 à 1.

```{call} Catalog.colors
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): Comment le cristal est tourné : trois angles d’Euler, appliqués à ses axes d’indices X, Y et Z. Avec `(0, 0, 0)`, on regarde le long de Z ; avec `(0, 90, 0)`, le long de Y ; avec `(0, 90, 90)`, le long de X.
stage_deg (list[float], °): Angles de la platine.
thickness_um (float, µm): Épaisseur de la lame.
mode (str): `"ppl"`, lumière naturelle ; `"xpl"`, lumière polarisée ; `"rl"`, lumière réfléchie.
composition (float | None): Composition d’un minéral qui peut varier, comme 0.3 pour un plagioclase An30. `None` prend la composition habituelle.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin, dont le retard grandit d’un bord à l’autre.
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

En haut, la biotite passe du jaune au brun quand la platine tourne : c’est le pléochroïsme. En bas, elle s’éteint tous les 90°.

## `Catalog.interference_figure`

La figure d’interférence d’un cristal seul, tourné comme vous voulez.

```{call} Catalog.interference_figure
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
euler_deg (tuple[float, float, float], °): Comment le cristal est tourné : trois angles d’Euler, appliqués à ses axes d’indices X, Y et Z. Avec `(0, 0, 0)`, on regarde le long de Z ; avec `(0, 90, 0)`, le long de Y ; avec `(0, 90, 90)`, le long de X.
stage_deg (float, °): Angle de la platine.
thickness_um (float, µm): Épaisseur de la lame.
composition (float | None): Composition d’un minéral qui peut varier, comme 0.3 pour un plagioclase An30. `None` prend la composition habituelle.
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin, dont le retard grandit d’un bord à l’autre.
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

Une croix qui reste fermée signale un cristal uniaxe. Deux courbes séparées signalent un cristal biaxe ; plus elles sont proches, plus l’angle 2V est petit.

## `Catalog.reflected_color`

La couleur d’un minéral en lumière réfléchie : rouge, vert et bleu, de 0 à 1.

```{call} Catalog.reflected_color
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
```

```{run}
:images: pyrite.png = la pyrite; magnetite.png = la magnétite
import raylith
from PIL import Image

catalog = raylith.Catalog()
for name in ("pyrite", "magnetite"):
    color = tuple(round(255 * part) for part in catalog.reflected_color(name))
    print(name, color)
    Image.new("RGB", (240, 80), color).save(f"{name}.png")
```

Les trois nombres sont le rouge, le vert et le bleu, de 0 à 255. La pyrite est claire et un peu jaune ; la magnétite est grise. C’est ainsi que l’on distingue les minerais au microscope.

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

Gris, blanc, jaune, rouge : c’est le premier ordre. Les couleurs reviennent ensuite, de plus en plus pâles.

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
plate_nm (float | None, nm): Retard d’une lame auxiliaire : 530 pour la lame rouge. Deux valeurs font un coin, dont le retard grandit d’un bord à l’autre.
aperture (float): Ouverture de l’objectif, vue au bord du disque.
size_px (int): Côté de l’image, en pixels.
exposure (float | None): Luminosité. `None` prend celle qui convient au mode.
camera (Camera | None): Ce que l’instrument ajoute à l’image : flou, bruit, teinte. `None` donne l’image idéale.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
bits (int): 8 ou 16 bits pour chaque couleur.
```

```{run}
:images: quartz.png = le quartz; muscovite.png = la muscovite
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
found = raylith.conoscopy.figures(section, minerals=["quartz", "muscovite"], pick="optic_axis", least_um=20)

for figure in found:
    truth = figure.truth
    print(truth["mineral"], truth["optic_class"], truth["optic_sign"], truth["two_v_deg"])
    Image.fromarray(figure.image).save(f"{truth['mineral']}.png")
```

`uniaxial` veut dire un seul axe optique, comme le quartz ; `biaxial`, deux axes, comme la muscovite. `positive` et `negative` sont le signe optique. Le dernier nombre est 2V, l’angle entre les deux axes.

## `conoscopy.Figure`

Une figure : son `image`, et dans `truth` ce qu’elle doit montrer, comme la classe optique, le signe et 2V.

```{call} conoscopy.Figure
image (array): L’image.
truth (dict): Ce qu’elle doit montrer.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
figure = raylith.conoscopy.figures(section, minerals=["quartz"], least_um=20)[0]

print(figure.image.shape)
print(list(figure.truth))
```

Une image de 200 pixels sur 200, et tout ce que l’on sait du grain : sa place (`column`, `row`), ses indices, ses axes.
