# raylith.measure : les mesures du pétrographe

Chaque mesure est donnée à côté de ce qui est vraiment là. Les résultats sont de simples nombres, listes et dictionnaires.

## `measure.point_count`

Compte des points, comme avec une platine à chariot, et dit de combien le comptage se trompe. Voyez [le guide](../guides/point-counting).

```{call} measure.point_count
section (ThinSection): La lame à mesurer ou à montrer.
points (int): Nombre de points, à peu près.
of (str): `"mineral"`, ou `"structure"` pour pores, grains, matrice et fissures.
pattern (str): `"grid"`, une grille carrée, ou `"random"`, au hasard.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
deviations (float): Largeur de l’erreur, en écarts types.
trials (int): Comptages refaits ailleurs, pour trouver l’erreur réelle.
sections (int): Autres lames coupées dans la même roche, pour dire à quel point une seule la représente.
```

## `measure.rock_name`

Le nom que donnent les parts des minéraux, avec les diagrammes habituels. C’est vous qui choisissez le diagramme. Voyez [le guide](../guides/rock-name).

```{call} measure.rock_name
section (ThinSection): La lame à mesurer ou à montrer.
scheme (str): `"qapf"` pour les roches refroidies en profondeur, `"volcanic"` pour les laves, `"folk"` pour les grès.
least_albite (float): Un plagioclase qui a moins d’anorthite que cela compte comme un feldspath alcalin.
least_share (float): Pour un grès : ne donne pas de nom quand les grains remplissent moins que cette part.
```

## `measure.real_sizes`

Les vraies parts et tailles dans la roche, à côté de celles que l’on voit. Voyez [le guide](../guides/grain-size).

```{call} measure.real_sizes
section (ThinSection): La lame à mesurer ou à montrer.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

## `measure.pores`

Tailles, formes et liaisons des pores. Avec `depth_um`, elle dit aussi comment ils se rejoignent dans la roche, au-dessus et au-dessous de la lame. Voyez [le guide](../guides/pores).

```{call} measure.pores
section (ThinSection): La lame à mesurer ou à montrer.
least_px (int): Laisse de côté ce qui est plus petit que ce nombre de pixels.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
points (int): Points le long du plus grand côté : plus il y en a, plus les détails sont fins.
```

## `measure.size_distribution`

Combien de cristaux de chaque taille contient un millimètre cube de roche. Par défaut, elle n’utilise que ce que montre un microscope, et le corrige : une coupe est plus petite que son grain, et les gros grains sont coupés plus souvent.

```{call} measure.size_distribution
section (ThinSection): La lame à mesurer ou à montrer.
mineral (str | None): Un seul minéral. `None` les prend tous.
real (bool): Prend plutôt les vrais diamètres, que seule une simulation connaît.
correction (str): `"spheres"`, `"blocks"` ou `"none"`.
shape (list | None): Pour des blocs : leurs proportions, comme `[1, 4, 5]`.
edges_um (list | None, µm): Limites des classes de taille. `None` les fait seule.
per_decade (int): Nombre de classes pour chaque facteur dix.
least_grains (int): Les classes qui ont moins de grains que cela ne servent pas à la tendance.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

## `measure.contacts`

Quels minéraux se touchent, comparé à ce que donnerait le hasard. Un `ratio` au-dessus de 1 dit qu’ils se rassemblent, au-dessous de 1 qu’ils s’évitent. S’il est plus près de 1 que deux fois `error`, il ne dit rien.

```{call} measure.contacts
section (ThinSection): La lame à mesurer ou à montrer.
leave_out (list[str]): Minéraux à ignorer, comme `"pore"`.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
pair = raylith.measure.contacts(section)["quartz"]["biotite"]

print(f"quartz against biotite: {pair['ratio']:.2f} times what chance would give, error {pair['error']:.2f}")
```

## `measure.junctions`

Points où trois grains se rencontrent, et angles entre leurs contacts : 120 degrés dans une roche à l’équilibre à haute température. Une lame coupe les contacts en biais : même alors, les angles s’étalent autour de 120.

```{call} measure.junctions
section (ThinSection): La lame à mesurer ou à montrer.
reach_um (float | None, µm): Jusqu’où les contacts sont suivis à partir du point. `None` prend 8 pixels.
least_points (int): Longueur minimale d’un contact, en côtés de pixel.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

## `measure.misorientation`

Angles entre les cristaux d’un même minéral qui se touchent, à côté de ceux de tous ses cristaux. Des voisins plus semblables que le hasard signalent une recristallisation.

```{call} measure.misorientation
section (ThinSection): La lame à mesurer ou à montrer.
mineral (str | None): Un seul minéral. `None` les prend tous.
step_deg (float, °): Largeur des classes de l’histogramme.
low_deg (float, °): Au-dessous de cet angle, un cristal compte comme divisé en sous-grains.
most_pairs (int): Nombre de paires tirées au hasard, au plus.
```

## `measure.lattice`

Comment les cristaux de chaque minéral sont tournés. `j_index` vaut 1 sans ordre, et grandit quand ils s’alignent ; au-dessous d’une cinquantaine de grains, le hasard seul le déplace beaucoup.

```{call} measure.lattice
section (ThinSection): La lame à mesurer ou à montrer.
mineral (str | None): Un seul minéral. `None` les prend tous.
```

## `measure.roundness`

Arrondi et sphéricité des grains, pour les sables et les grès. Prenez des pixels assez petits : un grain de moins de 30 pixels de large est laissé de côté, et `too_small` dit combien.

```{call} measure.roundness
section (ThinSection): La lame à mesurer ou à montrer.
mineral (str | None): Un seul minéral. `None` les prend tous.
least_px (int): Laisse de côté ce qui est plus petit que ce nombre de pixels.
smoothing (float): Lissage des contours, qui efface les marches des pixels.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("sandstone").cut(1000, 750, pixel_um=4, seed=2)
sand = raylith.measure.roundness(section)["all"]

print(list(sand))
print(f"roundness {sand['roundness']['mean']:.2f}, sphericity {sand['sphericity']['mean']:.2f}")
```

## `measure.cracks`

Les fissures une par une : le long des contacts, à travers plusieurs grains, ou dans un seul. Et les grains qu’elles cassent.

```{call} measure.cracks
section (ThinSection): La lame à mesurer ou à montrer.
near_um (float | None, µm): Distance sous laquelle une fissure compte comme longeant un contact. `None` prend 1,5 pixel.
least_um (float, µm): Laisse de côté les plus courtes.
```

```{run}
import raylith

rock = raylith.Rock("granite").replace(damage={"breaks": 0.6})
cracks = raylith.measure.cracks(rock.cut(1000, 750, pixel_um=5, seed=2))

for kind in ("along", "through", "inside"):
    print(f"{kind:8} {cracks[kind]['cracks']:4} cracks, {cracks[kind]['share']:.0%} of the length")
```

## `measure.inside`

Ce que contiennent les cristaux de chaque minéral, en parts de sa surface : macles, lamelles, paillettes de mica, nuages, clivages, fissures, inclusions.

```{call} measure.inside
section (ThinSection): La lame à mesurer ou à montrer.
level (float): Noirceur à partir de laquelle un endroit compte comme altéré, clivé ou fissuré.
```

## `measure.run`

Une mesure par son nom, avec ses options : c’est ce qu’utilisent les fichiers et le terminal.

```{call} measure.run
section (ThinSection): La lame à mesurer ou à montrer.
name (str): Nom de la mesure, comme `"pores"`.
options (dict | None): Ses paramètres.
```
