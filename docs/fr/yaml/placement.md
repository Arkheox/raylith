# Les minéraux : où sont les grains

Comment les grains d’une phase sont posés dans la roche : à plat, en groupes, en veines, en lits.

## `phases.placement.alignment`

```{setting} phases.placement.alignment
Aligne les cristaux avec la foliation : 0, ils sont tournés au hasard ; 1, ils sont tous couchés à plat. Le cristal entier tourne, forme et intérieur ensemble.
```

## `phases.placement.clustering`

```{setting} phases.placement.clustering
Chance qu’un grain pousse contre un autre de la même sorte, de 0 à 1.
```

## `phases.placement.domain_um`

```{setting} phases.placement.domain_um
:without: chaque grain a sa propre orientation
Les grains plus proches que cette distance sont tournés de la même façon, comme les morceaux d’un même grand cristal. En lumière polarisée, ils deviennent noirs ensemble.
```

## `phases.placement.loose`

```{setting} phases.placement.loose
`true` (vrai) empêche les grains de se toucher, comme un sable pris dans la résine.
```

## `phases.placement.vein`

```{setting} phases.placement.vein
`true` (vrai) fait du minéral une veine, avec des marches le long de ses bords ; `shape.roughness_um` donne leur hauteur. Pour que la veine traverse toute la roche, il faut aussi un cristal très long et très mince : ici `size_um: 12000` et `stretch: [1, 0.006, 1]`.
```

## `phases.placement.branches`

```{setting} phases.placement.branches
Nombre de veines plus minces qui partent de chaque veine, ou les unes des autres.
```

## `phases.placement.wrapped`

```{setting} phases.placement.wrapped
`true` (vrai) pour des grains durs dans une roche qui s’est déformée autour d’eux : les feuillets et tous les autres minéraux les contournent. Ici, des grenats dans un micaschiste.
```

## `phases.placement.layering`

```{setting} phases.placement.layering
:without: 0 : n’importe quel lit
Dans une roche à lits clairs et sombres (`foliation.layers`), les lits que les grains préfèrent : 1, seulement les sombres ; -1, seulement les clairs ; 0, n’importe lesquels.
```
