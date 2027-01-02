# La mosaïque

Des grains qui s’emboîtent et remplissent la place laissée par les autres. Chaque roche en a une : le quartz d’un quartzite, la pâte d’une lave, le ciment d’un grès.

## `mosaic.size_um`

```{setting} mosaic.size_um
Taille habituelle de ses grains, en micromètres.
```

## `mosaic.size_spread`

```{setting} mosaic.size_spread
0 donne des grains d’une seule taille, 1 des grains très inégaux.
```

## `mosaic.suture_um`

```{setting} mosaic.suture_um
Hauteur des vagues que font les contacts entre les grains, en micromètres. 0 donne des contacts lisses, comme dans un marbre resté longtemps chaud ; un nombre plus grand, des contacts dentelés, comme dans une roche déformée.
```

## `mosaic.flattening`

```{setting} mosaic.flattening
Largeur des grains, divisée par leur hauteur.
```

## `mosaic.matrix`

```{setting} mosaic.matrix
`true` (vrai) quand la mosaïque est une matrice ou un ciment, c’est-à-dire ce qui remplit l’espace entre les grains. L’image ne change pas ; seules les mesures la comptent à part.
```
