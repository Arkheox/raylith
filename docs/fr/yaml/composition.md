# Les minéraux : composition, couleur et macles

De quoi sont faits les cristaux d’une phase, leur couleur, et leurs macles. Un cristal maclé est fait de parties tournées l’une par rapport à l’autre ; en lumière polarisée, on les voit en bandes, appelées lamelles.

## `phases.composition.mean`

```{setting} phases.composition.mean
:without: la composition habituelle du minéral
Composition des minéraux qui peuvent varier, comme le plagioclase ou l’olivine, de 0 à 1. On peut l’écrire comme les géologues : `An50` pour un plagioclase à moitié calcique, `Fo85` pour une olivine à 85 % magnésienne, `En70` pour un pyroxène. Les couleurs en lumière polarisée changent avec elle.
```

## `phases.composition.spread`

```{setting} phases.composition.spread
:without: 0 : tous les grains sont pareils
De combien la composition change d’un grain à l’autre.
```

## `phases.composition.zoning`

```{setting} phases.composition.zoning
:without: 0 : la même du cœur au bord
De combien la composition change du cœur d’un grain à son bord.
```

## `phases.color.variety`

```{setting} phases.color.variety
:without: la couleur la plus courante du minéral
Une autre couleur habituelle du même minéral. La biotite est brune, `red` (rouge) quand elle est riche en titane, `green` (verte) quand elle est riche en fer ferrique. La hornblende est verte ou `brown` (brune). La chlorite est grise ou `brown` (brune) entre polariseurs croisés. Les serpentines sont presque incolores ou `yellow` (jaunes). La blende va du jaune au brun, ou `pale` (pâle), ou `dark` (sombre). L’augite est gris-vert, ou `brown` (brune), ou `green` (verte) dans les roches alcalines. Le grenat est rose, ou `pale`, presque gris. Une roche changée par `vary` peut en tirer une au hasard.
```

## `phases.color.depth`

```{setting} phases.color.depth
Force de la couleur : 2 absorbe la lumière comme une lame deux fois plus épaisse, 0 efface la couleur. `vary` la change un peu dans chaque roche.
```

## `phases.twins.width_um`

```{setting} phases.twins.width_um
:without: elle suit la taille du grain
Largeur habituelle des lamelles des macles, en micromètres.
```

## `phases.twins.taper`

```{setting} phases.twins.taper
À quel point les lamelles s’amincissent jusqu’à disparaître, de 0 à 1. Ce nombre est grand dans les roches déformées.
```

## `phases.twins.share`

```{setting} phases.twins.share
:without: celle habituelle du minéral : 0.92 pour le plagioclase, 0.3 pour les croix de la staurotide
Part des cristaux qui ont des macles, de 0 à 1. On en voit un peu moins : la lame peut passer à côté des macles d’un cristal qui en a.
```

## `phases.twins.cross_deg`

```{setting} phases.twins.cross_deg
:without: les deux : 9 croix sur 10 à 60 degrés, comme on l’a compté sur de vrais cristaux
Pour la staurotide, dont les cristaux poussent l’un à travers l’autre et font des croix : 60 ne garde que les croix à 60 degrés, 90 que les croix droites. Ici, les cristaux sont couchés pour que la lame coupe les croix à plat.
```
