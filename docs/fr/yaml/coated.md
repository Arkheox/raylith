# Ooïdes, coquilles et fossiles

Un ooïde est une petite boule de calcaire faite de couches, comme une perle. Ces clés agissent sur des grains `rounded` faits de petits cristaux, dont `inside.aggregate_um` donne la taille.

## `phases.inside.fibres`

```{setting} phases.inside.fibres
:without: les petits cristaux sont tournés au hasard
Range les petits cristaux. `across` les met en travers des couches du grain, comme les rayons d’une roue : c’est le cas de beaucoup d’ooïdes. `along` les couche le long des couches, comme dans beaucoup de coquilles. Avec `across`, un grain rond montre en lumière polarisée une croix sombre, qui ne bouge pas quand la platine tourne.
```

## `phases.inside.growth_um`

```{setting} phases.inside.growth_um
:without: pas de couches de croissance
Épaisseur des couches de croissance, en micromètres. Certaines sont plus sombres que d’autres.
```

## `phases.inside.core`

```{setting} phases.inside.core
:without: 0 : pas de cœur
Largeur d’un cœur sombre, fait de boue, divisée par celle du grain, de 0 à 1. Sur l’image, beaucoup de grains n’en montrent pas : la lame est passée à côté.
```

## `phases.inside.chambers.wall_um`

```{setting} phases.inside.chambers.wall_um
Une coquille peut contenir des loges, les petites chambres que l’animal a laissées. Épaisseur de leurs parois, en micromètres.
```

## `phases.inside.chambers.turns`

```{setting} phases.inside.chambers.turns
Nombre de tours de la spirale que suivent les loges. 0 fait une coquille simple, avec un seul creux.
```

## `phases.inside.chambers.per_turn`

```{setting} phases.inside.chambers.per_turn
Nombre de loges dans le dernier tour ; les tours du centre en ont moins. 0 fait une spirale sans cloisons.
```

## `phases.inside.chambers.cement_um`

```{setting} phases.inside.chambers.cement_um
:without: les loges contiennent de la boue
Taille des cristaux qui remplissent les loges, en micromètres.
```
