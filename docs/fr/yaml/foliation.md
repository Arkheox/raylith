# La foliation et les plis

Ce qui incline, plisse ou met en lits toute la roche.

## `foliation.tilt_deg`

```{setting} foliation.tilt_deg
Pente de la foliation dans l’image, en degrés. Les grains la suivent si leur `placement.alignment` est supérieur à 0.
```

## `foliation.lineation_deg`

```{setting} foliation.lineation_deg
De combien la linéation sort de l’image : 0 dans l’image, 90 le long de la lumière. Ici, les axes c du quartz la suivent, avec la lame auxiliaire de 530 nm : vus par le bout, ils ne gardent que le pourpre de cette lame.
```

## `foliation.fold.wavelength_um`

```{setting} foliation.fold.wavelength_um
Distance d’un pli au suivant, en micromètres.
```

## `foliation.fold.amplitude_um`

```{setting} foliation.fold.amplitude_um
Hauteur des plis, en micromètres.
```

## `foliation.layers.spacing_um`

```{setting} foliation.layers.spacing_um
Des lits clairs et sombres le long de la foliation, comme dans un gneiss : distance habituelle d’un lit sombre au suivant, en micromètres. Ils agissent sur les minéraux dont le `placement.layering` n’est pas 0.
```

## `foliation.layers.share`

```{setting} foliation.layers.share
Part de la roche que prennent les lits sombres, de 0 à 1. La quantité de chaque minéral ne change pas : dans des lits minces, les micas se serrent.
```
