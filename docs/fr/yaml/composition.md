# Les minéraux : composition et macles

De quoi sont faits les cristaux d’une phase, et comment ils sont maclés.

## `phases.composition.mean`

```{setting} phases.composition.mean
Place dans une solution solide, de 0 à 1. S’écrit aussi `An50`, `Fo85` ou `En70`. Les indices suivent, et avec eux les couleurs en lumière polarisée.
```

## `phases.composition.spread`

```{setting} phases.composition.spread
De combien la composition change d’un grain à l’autre.
```

## `phases.composition.zoning`

```{setting} phases.composition.zoning
De combien elle change du cœur d’un grain à son bord.
```

## `phases.twins.width_um`

```{setting} phases.twins.width_um
Largeur habituelle des lamelles, en micromètres. Sans cette clé, elle suit la taille du grain.
```

## `phases.twins.taper`

```{setting} phases.twins.taper
À quel point les lamelles s’amincissent et disparaissent, de 0 à 1. Élevé dans les roches déformées.
```

## `phases.twins.share`

```{setting} phases.twins.share
Part des cristaux qui ont des macles, de 0 à 1. Sans cette clé, 0.92 pour le plagioclase et 0.3 pour les croix de la staurotide. La lame peut manquer les macles d’un cristal qui en a.
```

## `phases.twins.cross_deg`

```{setting} phases.twins.cross_deg
Pour la staurotide, dont les cristaux poussent l’un à travers l’autre : ne garde que les croix à 60 degrés, ou celles à 90. Sans cette clé, 9 croix sur 10 sont à 60 degrés, comme on l’a compté sur de vrais cristaux. Ici, les cristaux sont couchés pour que la lame coupe les croix à plat.
```
