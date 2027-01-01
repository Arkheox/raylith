# Les minéraux : lesquels, combien, quelle forme

`phases` est la liste des minéraux, dans l’ordre où ils cristallisent. Le premier prend sa place, et les suivants poussent autour de lui. Chaque ligne de la liste s’appelle une phase.

## `phases.mineral`

```{setting} phases.mineral
:without: aucune : à écrire, sauf si `rock` prend sa place
Un nom de `raylith list minerals`. `pore`, `air` (une bulle) et `glass` (du verre) marchent aussi.
```

## `phases.rock`

```{setting} phases.rock
:without: aucune : les grains sont des cristaux de `mineral`
À la place de `mineral` : chaque grain est un morceau de cette roche, donnée par son nom ou écrite sur place.
```

## `phases.fraction`

```{setting} phases.fraction
Part du volume de la roche, de 0 à 1. Une seule phase peut dire `rest`, le reste.
```

## `phases.habit`

```{setting} phases.habit
La forme des grains. `crystal` : un cristal avec ses propres faces. `anhedral` : un grain sans faces, au contour lobé. `rounded` : un grain usé, rond. `angular` : un grain cassé, anguleux. `mosaic` : des grains qui remplissent la place laissée par les autres.
```

## `phases.size_um`

```{setting} phases.size_um
La plus grande dimension d’un grain habituel, en micromètres. Une phase `mosaic` prend la taille de la mosaïque. [Cette clé a sa propre page](phases-size_um).
```

## `phases.shape.size_spread`

```{setting} phases.shape.size_spread
À quel point les tailles sont inégales : 0.1 pour une roche bien triée, 0.6 pour une roche mal triée.
```

## `phases.shape.stretch`

```{setting} phases.shape.stretch
Étire le cristal le long de ses trois axes (a*, b et c). Les mêmes faces donnent alors une aiguille ou une plaque.
```

## `phases.shape.roughness_um`

```{setting} phases.shape.roughness_um
Rugosité du contour : de combien il s’écarte d’une ligne lisse, en micromètres.
```

## `phases.shape.lobes`

```{setting} phases.shape.lobes
:without: 0.11, le réglage `shape.lobes`
Profondeur des golfes dans le contour d’un grain `anhedral`, divisée par la taille du grain.
```

## `phases.shape.alignment`

```{setting} phases.shape.alignment
:without: le contour tourne avec le cristal, comme le dit `placement.alignment`
Aligne les grains allongés avec la foliation : 0, ils sont tournés au hasard ; 1, ils sont tous couchés à plat. Seule leur forme tourne. Le cristal, à l’intérieur, garde sa propre direction, comme les grains de sable que l’eau a déposés à plat. Cette clé agit sur les grains `rounded`, `angular` et `anhedral`.
```

## `phases.shape.bow`

```{setting} phases.shape.bow
:without: 0 : le grain est droit
Courbe un grain plat, comme la valve d’un coquillage : 0 le laisse droit, 1 en fait une arche quatre fois plus large que haute. Cette clé agit sur les grains `rounded`, rendus plats par `shape.stretch`, ici `[1, 0.08, 0.8]`.
```
