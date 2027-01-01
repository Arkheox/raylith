# ThinSection : grains, pores et résumés

Les mesures d’une lame : une ligne pour chaque grain, ou un résumé pour l’ensemble.

## `ThinSection.grains`

Une ligne pour chaque grain, sous forme de colonnes de même longueur, prêtes pour un tableau : numéro, minéral, surface, diamètre, périmètre, centre, allongement, direction, voisins, orientation moyenne du cristal. Les pores sont laissés de côté. `cut` dit quels grains touchent le bord de l’image.

```{call} ThinSection.grains
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
grains = section.grains()

print(list(grains))
largest = grains["area_um2"].argmax()
print(grains["mineral"][largest], f"{grains['diameter_um'][largest]:.0f} µm")
```

## `ThinSection.stats`

Un résumé de la lame, minéral par minéral : part, nombre de grains, diamètres, direction principale, litage, et façon dont les cristaux sont tournés. Les parts sont des parts de la surface, et leur somme vaut 1.

```{call} ThinSection.stats
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
stats = section.stats()

for name, one in stats["minerals"].items():
    size = one["diameter_um"]
    print(f"{name:12} {one['share']:6.1%}  {one['grains']:4} grains  {size['mean'] if size else 0:.0f} µm")
```

## `ThinSection.pores`

Une ligne pour chaque pore, par son numéro dans `pore_map`. `raylith.measure.pores` en fait le résumé.

```{call} ThinSection.pores
```

## `ThinSection.true_grains`

La vraie taille de chaque grain vu dans la lame, qu’aucun microscope ne peut donner : Raylith connaît la roche au-dessus et au-dessous de la lame.

```{call} ThinSection.true_grains
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

## `ThinSection.true_stats`

Les vraies tailles et les vraies parts, à côté de celles que montre la lame. Elle sert à essayer les corrections qui passent de deux à trois dimensions. Un exemple est dans [le guide de la taille des grains](../guides/grain-size).

```{call} ThinSection.true_stats
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

## `ThinSection.pole_figure`

Figure de pôles : dans quelles directions pointe un axe des cristaux d’un minéral, en multiples d’une roche sans aucun ordre. `NaN` hors du disque.

```{call} ThinSection.pole_figure
mineral (str): Nom du minéral, comme dans `raylith.minerals()`.
axis (str | list): Axe du cristal : `"a"`, `"c"`, `"c*"`, `[x, y, z]`.
size_px (int): Côté de l’image, en pixels.
by (str): `"grain"` : chaque grain compte une fois ; `"area"` : selon sa surface.
halfwidth_deg (float | None, °): Lissage. `None` prend le réglage `measure.texture_halfwidth_deg`.
lower (bool): Montre les bouts des axes qui descendent, comme le font les géologues.
```

```{run}
:images: poles.png = les axes c du quartz : sombre là où ils se rassemblent
import numpy as np
import raylith
from PIL import Image

rock = raylith.Rock("quartzite").replace(phases=[{"mineral": "quartz", "fraction": 1, "lattice": "quartz_girdle"}])
figure = rock.cut(600, 600, pixel_um=10, seed=1).pole_figure("quartz", "c", size_px=300)
print(f"strongest: {np.nanmax(figure):.1f} times a rock without order")

grey = np.nan_to_num(1 - figure / np.nanmax(figure), nan=1)
Image.fromarray((255 * grey).astype(np.uint8)).save("poles.png")
```

## `ThinSection.check`

Vérifie que les grains remplissent exactement la lame, sans trous ni recouvrements. Les trois nombres valent 0 dans une lame saine.

```{call} ThinSection.check
```
