# Les dégâts

Ce que le temps, les forces de la Terre et la fabrication de la lame ont fait à la roche.

## `damage.weathering`

```{setting} damage.weathering
Fissures brunes à travers les grains et grains de poussière, de 0 à 1.
```

## `damage.cracks`

```{setting} damage.cracks
Fissures sombres et ouvertes, en faisceaux, comme dans une roche déformée, de 0 à 1.
```

## `damage.breaks`

```{setting} damage.breaks
Longues cassures presque droites, qui traversent plusieurs grains, de 0 à 1.
```

## `damage.crushed_contacts`

```{setting} damage.crushed_contacts
Traînées de poudre et courtes fissures entre les grains, de 0 à 1.
```

## `damage.open_contacts_um`

```{setting} damage.open_contacts_um
:without: 0 : les contacts restent fermés
Contacts qui se sont ouverts et que la résine remplit, noirs en lumière polarisée : leur plus grande largeur, en micromètres. La résine prend sa place sur les grains, donc la part des minéraux baisse.
```

## `damage.shear.angle_deg`

```{setting} damage.shear.angle_deg
Direction des bandes broyées, en degrés, comptée comme les angles de l’image.
```

## `damage.shear.spacing_um`

```{setting} damage.shear.spacing_um
Distance habituelle entre deux bandes, en micromètres.
```

## `damage.shear.crushing`

```{setting} damage.shear.crushing
De fissuré, 0, à broyé, 1 : des bandes plus larges et des éclats plus petits.
```

## `damage.patches.share`

```{setting} damage.patches.share
Des zones où l’eau a altéré la roche : quelle part de la roche elles couvrent. Un minéral y change d’autant plus que son `alteration.clouding` est grand.
```

## `damage.patches.size_um`

```{setting} damage.patches.size_um
Distance habituelle entre deux zones, en micromètres.
```

## `damage.patches.strength`

```{setting} damage.patches.strength
De pâle, 0, à sombre, 1. Les teintes brunes et vertes sont dans [les réglages du moteur](settings), groupes `patch` et `tint`.
```

## `damage.patches.along_cracks`

```{setting} damage.patches.along_cracks
:without: 0 : les zones sont n’importe où
L’eau entre par les fissures. 0 met les zones n’importe où ; 1 les met toutes le long des fissures demandées par `damage.cracks` et `damage.breaks`. La part de la roche qu’elles couvrent ne change pas.
```
