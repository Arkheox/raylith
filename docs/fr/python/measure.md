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

**Un exemple, son résultat et comment le lire :** [le guide du comptage de points](../guides/point-counting).

## `measure.rock_name`

Le nom que donnent les parts des minéraux, avec les diagrammes habituels. C’est vous qui choisissez le diagramme. Voyez [le guide](../guides/rock-name).

```{call} measure.rock_name
section (ThinSection): La lame à mesurer ou à montrer.
scheme (str): `"qapf"` pour les roches refroidies en profondeur, `"volcanic"` pour les laves, `"folk"` pour les grès.
least_albite (float): Un plagioclase qui a moins d’anorthite que cela compte comme un feldspath alcalin.
least_share (float): Pour un grès : ne donne pas de nom quand les grains remplissent moins que cette part.
```

**Un exemple, son résultat et comment le lire :** [le guide du nom de la roche](../guides/rock-name).

## `measure.real_sizes`

Les vraies parts et tailles dans la roche, à côté de celles que l’on voit. Voyez [le guide](../guides/grain-size).

```{call} measure.real_sizes
section (ThinSection): La lame à mesurer ou à montrer.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

**Un exemple, son résultat et comment le lire :** [le guide de la taille des grains](../guides/grain-size).

## `measure.pores`

Tailles, formes et liaisons des pores. Avec `depth_um`, elle dit aussi comment ils se rejoignent dans la roche, au-dessus et au-dessous de la lame. Voyez [le guide](../guides/pores).

```{call} measure.pores
section (ThinSection): La lame à mesurer ou à montrer.
least_px (int): Laisse de côté ce qui est plus petit que ce nombre de pixels.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
points (int): Points le long du plus grand côté : plus il y en a, plus les détails sont fins.
```

**Un exemple, son résultat et comment le lire :** [le guide des pores](../guides/pores).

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

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
sizes = raylith.measure.size_distribution(section, "quartz")

for low, high, grains, count in zip(sizes["low_um"], sizes["high_um"], sizes["grains"], sizes["per_mm3"]):
    if grains >= 5:
        print(f"de {low:4.0f} à {high:4.0f} µm : {count:.2f} cristaux")
```

Chaque ligne est une classe de taille, et son nombre dit combien de cristaux de quartz de cette taille contient un millimètre cube. On ne montre que les classes d’au moins 5 grains. Un 0 veut dire que les coupes de cette taille viennent toutes de grains plus gros, coupés près de leur bord.

## `measure.contacts`

Quels minéraux se touchent, comparé à ce que donnerait le hasard. Un `ratio` au-dessus de 1 dit qu’ils se rassemblent, au-dessous de 1 qu’ils s’évitent. `error` dit de combien ce rapport changerait, en plus ou en moins, sur une autre lame de la même roche. Ne croyez le rapport que s’il s’écarte de 1 de plus de deux fois cette erreur : 1,50 avec une erreur de 0,10 dit quelque chose, 1,15 non.

```{call} measure.contacts
section (ThinSection): La lame à mesurer ou à montrer.
leave_out (list[str]): Minéraux à ignorer, comme `"pore"`.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
pair = raylith.measure.contacts(section)["quartz"]["biotite"]

print(f"quartz contre biotite : {pair['ratio']:.2f} fois ce que donnerait le hasard, erreur {pair['error']:.2f}")
```

Le rapport est proche de 1, bien à l’intérieur de la marge d’erreur : le quartz et la biotite se touchent aussi souvent que le voudrait le hasard.

## `measure.junctions`

Les points où trois grains se rencontrent, et les angles entre leurs contacts. Dans une roche restée longtemps chaude, les trois angles sont égaux : 120 degrés chacun. Mais une lame coupe les contacts en biais, et les angles que l’on y mesure sont plus ou moins grands que 120.

```{call} measure.junctions
section (ThinSection): La lame à mesurer ou à montrer.
reach_um (float | None, µm): Jusqu’où les contacts sont suivis à partir du point. `None` prend 8 pixels.
least_points (int): Longueur minimale d’un contact, en côtés de pixel.
particles (bool): Avec `True`, chaque fragment de roche compte comme un seul grain.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(600, 450, pixel_um=8, seed=1)
meetings = raylith.measure.junctions(section)

angles = meetings["angle_deg"]
print(meetings["junctions"], "points")
print(f"{angles['mean']:.0f}° en moyenne, 8 sur 10 entre {angles['d10']:.0f}° et {angles['d90']:.0f}°")
```

La moyenne est toujours 120°, car trois angles font un tour complet. C’est l’écart qu’il faut regarder : plus il est étroit, plus la roche est proche de l’équilibre.

## `measure.misorientation`

Angles entre les cristaux d’un même minéral qui se touchent, à côté de ceux de tous ses cristaux. Des voisins plus semblables que le hasard signalent une recristallisation.

```{call} measure.misorientation
section (ThinSection): La lame à mesurer ou à montrer.
mineral (str | None): Un seul minéral. `None` les prend tous.
step_deg (float, °): Largeur des classes de l’histogramme.
low_deg (float, °): Au-dessous de cet angle, un cristal compte comme divisé en sous-grains.
most_pairs (int): Nombre de paires tirées au hasard, au plus.
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(600, 450, pixel_um=8, seed=1)
quartz = raylith.measure.misorientation(section, "quartz")["quartz"]

print(f"voisins   {quartz['neighbors']['mean']:.0f}°")
print(f"au hasard  {quartz['pairs']['mean']:.0f}°")
```

Ici, les deux nombres sont presque égaux : un cristal ne ressemble pas plus à son voisin qu’à n’importe quel autre.

## `measure.lattice`

Comment les cristaux de chaque minéral sont tournés. `j_index` vaut 1 quand ils sont tournés au hasard, et grandit quand ils s’alignent. Il faut au moins une cinquantaine de grains : avec moins, le hasard seul le fait monter.

```{call} measure.lattice
section (ThinSection): La lame à mesurer ou à montrer.
mineral (str | None): Un seul minéral. `None` les prend tous.
```

```{run}
import raylith

for name in ("quartzite", "quartz_mylonite"):
    section = raylith.Rock(name).cut(600, 450, pixel_um=8, seed=1)
    quartz = raylith.measure.lattice(section, "quartz")["quartz"]
    print(f"{name:16} J = {quartz['j_index']:.1f}")
```

Proche de 1, les cristaux du quartzite pointent partout. Ceux de la mylonite, une roche cisaillée, se ressemblent davantage.

## `measure.roundness`

Arrondi et sphéricité des grains, pour les sables et les grès. Prenez des pixels assez petits : un grain de moins de 30 pixels de large a trop peu de pixels pour qu’on voie ses coins, et il est laissé de côté. Dans la réponse, `too_small` est le nombre de grains laissés de côté pour cette raison. S’il est grand, refaites la lame avec un `pixel_um` plus petit.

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
print(f"arrondi {sand['roundness']['mean']:.2f}, sphéricité {sand['sphericity']['mean']:.2f}")
```

Les deux vont de 0 à 1. L’arrondi regarde les coins : des grains usés sont proches de 1. La sphéricité regarde la forme d’ensemble : 1 pour une boule. La première ligne donne les noms des résultats : `roundness`, l’arrondi, et `sphericity`, la sphéricité.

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

for kind, name in (("along", "le long"), ("through", "à travers"), ("inside", "dedans")):
    print(f"{name:10} {cracks[kind]['cracks']:4} fissures, {cracks[kind]['share']:.0%} de la longueur")
```

« Le long » suit les contacts, « à travers » coupe plusieurs grains, « dedans » reste dans un seul. Les fissures qui restent dans un grain sont les plus nombreuses.

## `measure.inside`

Ce que contiennent les cristaux de chaque minéral, en parts de sa surface : macles, lamelles, paillettes de mica, petits cristaux tenus à l’intérieur, nuages, clivages, fissures, inclusions.

```{call} measure.inside
section (ThinSection): La lame à mesurer ou à montrer.
level (float): Noirceur à partir de laquelle un endroit compte comme altéré, clivé ou fissuré.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
inside = raylith.measure.inside(section)

for mineral in ("quartz", "plagioclase"):
    one = inside[mineral]
    print(f"{mineral:12} macles {one['twinned']:.0%}   nuages {one['altered']:.0%}   fissures {one['cracked']:.0%}")
```

Le plagioclase est maclé et trouble ; le quartz n’est ni l’un ni l’autre, ou très peu. C’est une des façons de les distinguer.

## `measure.run`

Une mesure par son nom, avec ses options : c’est ce qu’utilisent les fichiers et le terminal.

```{call} measure.run
section (ThinSection): La lame à mesurer ou à montrer.
name (str): Nom de la mesure, comme `"pores"`.
options (dict | None): Ses paramètres.
```

```{run}
import raylith

section = raylith.Rock("granite").cut(1000, 750, pixel_um=10, seed=2)
counted = raylith.measure.run(section, "point_count", {"points": 300})
print(f"{counted['counts']['quartz']['share']:.0%} de quartz")
```

La même réponse que `raylith.measure.point_count(section, 300)`.
