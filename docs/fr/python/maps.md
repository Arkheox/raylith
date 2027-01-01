# ThinSection : les cartes exactes

Chaque carte est un tableau de la même forme que l’image : ce qui est vraiment là, pixel par pixel. C’est à cela que l’on entraîne ou que l’on vérifie un programme.

## Six cartes d’une même roche

La même lame à chaque fois. [`raylith.color_map`](image) change une carte en image.

```{run}
:images: mineral.png = `mineral_map`; grain.png = `grain_map`; distance.png = `distance_map`; retardation.png = `retardation_map`; extinction.png = `extinction_map`; twin.png = `twin_map`
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
for name in ("mineral", "grain", "distance", "retardation", "extinction", "twin"):
    Image.fromarray(raylith.color_map(section, name, legend=False)).save(f"{name}.png")
```

## `ThinSection.mineral_map`

Quel minéral : son rang dans `section.minerals`.

```{call} ThinSection.mineral_map
```

## `ThinSection.grain_map`

Quel grain : son numéro, 0 dans les pores et les bulles.

```{call} ThinSection.grain_map
```

## `ThinSection.particle_map`

La même, où chaque fragment de roche compte comme un seul grain.

```{call} ThinSection.particle_map
```

## `ThinSection.structure_map`

De quoi la roche est faite : 0 pores et bulles, 1 grains, 2 matrice ou ciment, 3 fissures.

```{call} ThinSection.structure_map
```

## `ThinSection.boundary_map`

Pixels qui touchent un autre grain, des deux côtés de chaque contact.

```{call} ThinSection.boundary_map
```

## `ThinSection.outline_map`

Les mêmes contacts, larges d’un seul pixel.

```{call} ThinSection.outline_map
```

## `ThinSection.distance_map`

Distance au contact entre grains le plus proche, en micromètres.

```{call} ThinSection.distance_map
```

## `ThinSection.thickness_map`

Épaisseur de la lame, en micromètres.

```{call} ThinSection.thickness_map
```

## `ThinSection.purity_map`

Part de la matière, derrière chaque pixel, qui appartient à son grain, de 0 à 1. Là où elle est basse, un contact traverse le pixel : aucune réponse unique n’y est juste.

```{call} ThinSection.purity_map
```

## `ThinSection.birefringence_map`

Biréfringence du cristal tel qu’il est coupé. `NaN` s’il est opaque.

```{call} ThinSection.birefringence_map
```

## `ThinSection.retardation_map`

Différence de marche gagnée dans le grain, en nanomètres : c’est elle qui donne la couleur en lumière polarisée.

```{call} ThinSection.retardation_map
```

## `ThinSection.extinction_map`

Angle de la platine où le cristal s’éteint, de 0 à 90 degrés.

```{call} ThinSection.extinction_map
```

## `ThinSection.slow_map`

Direction de la vibration lente, de 0 à 180 degrés.

```{call} ThinSection.slow_map
```

## `ThinSection.optic_axis_map`

Où pointe l’axe optique : direction, puis plongement, en degrés.

```{call} ThinSection.optic_axis_map
```

## `ThinSection.orientation_map`

Comment chaque cristal est tourné : trois angles d’Euler, en degrés.

```{call} ThinSection.orientation_map
```

## `ThinSection.quaternion_map`

La même chose en quaternions `w, x, y, z`. Ici, y descend, comme dans l’image ; `raylith.flip_y` les donne avec y qui monte, pour MTEX.

```{call} ThinSection.quaternion_map
```

## `ThinSection.misorientation_map`

Angle entre les cristaux des deux côtés d’un contact entre deux grains d’un même minéral, en degrés. `NaN` ailleurs.

```{call} ThinSection.misorientation_map
```

## `ThinSection.twin_map`

Macles : 0 le cristal lui-même, 1 et 2 ses deux familles de macles, 3 les deux à la fois.

```{call} ThinSection.twin_map
```

## `ThinSection.intergrowth_map`

Autres minéraux poussés dans les grains : 0 aucun, 1 lamelles, 2 quartz de myrmékite, 3 un minéral qui a remplacé le grain, 4 paillettes de mica blanc.

```{call} ThinSection.intergrowth_map
```

## `ThinSection.composition_map`

Composition des solutions solides, zonage compris : 0.35 pour An35. `NaN` dans les autres minéraux.

```{call} ThinSection.composition_map
```

## `ThinSection.cleavage_map`

Clivages, par la noirceur qu’ils ajoutent. `cleavage_map() > 0.05` donne un masque.

```{call} ThinSection.cleavage_map
```

## `ThinSection.crack_map`

Fractures des cristaux et de la roche, par la noirceur qu’elles ajoutent.

```{call} ThinSection.crack_map
```

## `ThinSection.crushed_map`

La part de `crack_map` qui vient des contacts broyés.

```{call} ThinSection.crushed_map
```

## `ThinSection.fracture_map`

Numéro de la fissure de chaque pixel, 0 s’il n’y en a pas. Là où des fissures se croisent, chacune continue par le chemin le plus droit.

```{call} ThinSection.fracture_map
networks (bool): Avec `True`, toutes les fissures qui se touchent n’en font qu’une.
```

## `ThinSection.inclusion_map`

Bulles, fines inclusions plates et chapelets de magnétite, par la noirceur qu’ils ajoutent.

```{call} ThinSection.inclusion_map
```

## `ThinSection.alteration_map`

Nuages dans les cristaux altérés et taches brunes, par la noirceur qu’ils ajoutent.

```{call} ThinSection.alteration_map
```

## `ThinSection.pore_map`

Numéro du pore de chaque pixel, 0 dans les grains.

```{call} ThinSection.pore_map
```
