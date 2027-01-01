# Les minéraux : où sont les grains

Comment les grains d’une phase sont posés dans la roche : à plat, en groupes, en veines, en lits.

## `phases.placement.alignment`

```{setting} phases.placement.alignment
0 quand les grains sont posés au hasard, 1 quand tous sont couchés dans la foliation.
```

## `phases.placement.clustering`

```{setting} phases.placement.clustering
Chance qu’un grain pousse contre un autre de la même sorte, de 0 à 1.
```

## `phases.placement.domain_um`

```{setting} phases.placement.domain_um
Les grains plus proches que cette distance partagent une seule orientation, comme des morceaux d’un même grand cristal : ils s’éteignent ensemble.
```

## `phases.placement.loose`

```{setting} phases.placement.loose
`true` garde les grains à distance les uns des autres, comme un sable pris dans la résine.
```

## `phases.placement.vein`

```{setting} phases.placement.vein
`true` pour une veine : ses bords prennent des marches, aussi hautes que `shape.roughness_um`. Pour traverser toute la roche, le minéral doit aussi être une feuille mince et très longue : ici `size_um: 12000` et `stretch: [1, 0.006, 1]`.
```

## `phases.placement.branches`

```{setting} phases.placement.branches
Nombre de veines plus minces qui partent de chaque veine, ou les unes des autres.
```

## `phases.placement.wrapped`

```{setting} phases.placement.wrapped
`true` pour des grains durs dans une roche qui a flué : la foliation et tous les autres minéraux se courbent autour d’eux. Ici, des grenats dans un micaschiste.
```

## `phases.placement.layering`

```{setting} phases.placement.layering
Quels lits de `foliation.layers` les grains préfèrent : 1 seulement les sombres, -1 seulement les clairs, 0 n’importe lesquels.
```
