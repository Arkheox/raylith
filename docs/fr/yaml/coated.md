# Ooïdes, coquilles et fossiles

Pour des grains `rounded` faits de petits cristaux : `inside.aggregate_um` donne la taille de ces cristaux.

## `phases.inside.fibres`

```{setting} phases.inside.fibres
Met les petits cristaux en ordre : `across`, en travers des couches du grain, comme dans beaucoup d’ooïdes et dans les parois des foraminifères, ou `along`, le long des couches, comme dans beaucoup de coquilles. Dans un grain rond, `across` dessine une croix sombre dont les bras restent le long des polariseurs quand la platine tourne ; avec `along`, cela dépend de la façon dont la lame coupe le grain.
```

## `phases.inside.growth_um`

```{setting} phases.inside.growth_um
Épaisseur des couches de croissance, en micromètres. Certaines sont plus sombres que d’autres.
```

## `phases.inside.core`

```{setting} phases.inside.core
Largeur d’un cœur sans ordre, sombre comme de la boue, divisée par celle du grain, de 0 à 1. La lame manque le cœur de beaucoup de grains.
```

## `phases.inside.chambers.wall_um`

```{setting} phases.inside.chambers.wall_um
Loges que l’animal a laissées dans sa coquille : épaisseur des parois, en micromètres.
```

## `phases.inside.chambers.turns`

```{setting} phases.inside.chambers.turns
Nombre de tours de la spirale que suivent les loges. 0 laisse un seul creux dans une seule paroi, comme chez un ostracode.
```

## `phases.inside.chambers.per_turn`

```{setting} phases.inside.chambers.per_turn
Nombre de loges dans le dernier tour ; il y en a moins dans ceux du centre. 0 laisse une spirale sans cloisons.
```

## `phases.inside.chambers.cement_um`

```{setting} phases.inside.chambers.cement_um
Taille des cristaux qui remplissent les loges, en micromètres. Sans cette clé, elles contiennent de la boue.
```
