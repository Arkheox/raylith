# Les minéraux : lesquels, combien, quelle forme

`phases` est la liste des minéraux, du premier qui cristallise au dernier : un minéral pousse par-dessus ceux qui le suivent. Chaque ligne de la liste s’appelle une phase.

## `phases.mineral`

```{setting} phases.mineral
Un nom de `raylith list minerals`. `pore`, `air` (une bulle) et `glass` (du verre) marchent aussi.
```

## `phases.rock`

```{setting} phases.rock
À la place de `mineral` : chaque grain est un morceau de cette roche, donnée par son nom ou écrite sur place.
```

## `phases.fraction`

```{setting} phases.fraction
Part du volume de la roche, de 0 à 1. Une seule phase peut dire `rest`, le reste.
```

## `phases.habit`

```{setting} phases.habit
`crystal` a ses propres faces, `anhedral` est lobé, `rounded` est usé, `angular` est cassé. La valeur par défaut, `mosaic`, remplit ce que les autres laissent.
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
Étire le cristal le long de a*, b et c : une aiguille ou une plaque, à partir des mêmes faces.
```

## `phases.shape.roughness_um`

```{setting} phases.shape.roughness_um
De combien le contour s’écarte de sa forme idéale, en micromètres.
```

## `phases.shape.lobes`

```{setting} phases.shape.lobes
Profondeur des golfes d’un grain `anhedral`, en part de sa taille.
```

## `phases.shape.alignment`

```{setting} phases.shape.alignment
Couche dans la foliation le contour des grains sans faces, de 0 à 1. Le cristal, à l’intérieur, garde sa propre direction, comme dans un sédiment.
```

## `phases.shape.bow`

```{setting} phases.shape.bow
Courbe un grain `rounded` le long de son axe le plus court, comme la valve d’un coquillage : 0 est plat, 1 fait une arche dont la hauteur est le quart de la largeur. Il faut un `shape.stretch` plat, ici `[1, 0.08, 0.8]`.
```
