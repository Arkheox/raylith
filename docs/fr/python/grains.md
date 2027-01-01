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

La première ligne donne les colonnes : `area_um2` est la surface, `perimeter_um` le périmètre, `aspect` l’allongement, `neighbors` le nombre de voisins. La seconde lit une ligne du tableau : le plus gros grain, son minéral et son diamètre.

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

Pour chaque minéral : sa part de l’image, son nombre de grains et leur diamètre moyen. Les pores (`pore`) n’ont pas de grains.

## `ThinSection.pores`

Une ligne pour chaque pore, par son numéro dans `pore_map`. `raylith.measure.pores` en fait le résumé.

```{call} ThinSection.pores
```

```{run}
import raylith

section = raylith.Rock("sandstone").cut(1000, 750, pixel_um=4, seed=2)
pores = section.pores()

largest = pores["area_um2"].argmax()
print(len(pores["area_um2"]), "pores")
print(f"le plus grand : {pores['diameter_um'][largest]:.0f} µm, circularité {pores['circularity'][largest]:.2f}")
```

Le diamètre est celui du disque aussi grand que le pore. La circularité vaut 1 pour un disque, et baisse quand le contour est tordu.

## `ThinSection.true_grains`

La vraie taille de chaque grain vu dans la lame, qu’aucun microscope ne peut donner : Raylith connaît la roche au-dessus et au-dessous de la lame.

```{call} ThinSection.true_grains
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
grains = section.true_grains()

quartz = grains["mineral"] == "quartz"
for name in ("seen_diameter_um", "diameter_um"):
    print(f"{name:17} {grains[name][quartz].mean():.0f} µm")
```

`seen_diameter_um` est la taille dans la lame, `diameter_um` la vraie, dans la roche. La lame montre les grains plus petits qu’ils ne sont.

## `ThinSection.true_stats`

Les vraies tailles et les vraies parts, à côté de celles que montre la lame. Elle sert à essayer les corrections qui passent de deux à trois dimensions. Un exemple est dans [le guide de la taille des grains](../guides/grain-size).

```{call} ThinSection.true_stats
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

**Un exemple, son résultat et comment le lire :** [le guide de la taille des grains](../guides/grain-size).

## `ThinSection.pole_figure`

Figure de pôles : un disque qui montre dans quelles directions pointe un axe des cristaux d’un minéral. 1 veut dire autant que dans une roche sans ordre ; 2, deux fois plus. Hors du disque, `NaN` : aucune valeur.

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
print(f"au plus fort : {np.nanmax(figure):.1f} fois une roche sans ordre")

grey = np.nan_to_num(1 - figure / np.nanmax(figure), nan=1)
Image.fromarray((255 * grey).astype(np.uint8)).save("poles.png")
```

Les axes se rassemblent dans une bande, de haut en bas : les géologues l’appellent une guirlande. Dans une roche sans ordre, le disque serait d’un gris uniforme.

## `ThinSection.check`

Vérifie que les grains remplissent exactement la lame, sans trous ni recouvrements. Les trois nombres valent 0 dans une lame saine.

```{call} ThinSection.check
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
print(section.check())
```

Aucun trou (`holes`), aucun recouvrement (`overlaps`), aucune couche cassée (`broken_layers`) : la lame est saine. `single_pixel_grains` compte les grains si petits qu’ils ne remplissent qu’un pixel. Ce n’est pas une erreur.
