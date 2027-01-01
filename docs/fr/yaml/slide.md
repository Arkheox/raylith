# La lame et le microscope

Ces clés ne sont pas dans le fichier de roche : elles vont dans un fichier de simulation, dans la commande `raylith render`, et dans les fonctions `Rock.cut` et `ThinSection.image`.

## `cut.thickness_um`

```{setting} cut.thickness_um
Épaisseur de la lame, en micromètres. 30 est la règle : le quartz est alors gris à blanc.
```

## `cut.seed`

```{setting} cut.seed
Numéro du tirage au hasard qui place les grains. Le même numéro donne toujours la même image.
```

## `view.mode`

```{setting} view.mode
La lumière. `ppl` : la lumière naturelle, avec un seul polariseur. `xpl` : la lumière polarisée, entre deux polariseurs croisés. `rl` : la lumière réfléchie, pour les minerais.
```

## `view.stage_deg`

```{setting} view.stage_deg
:without: 0
Angle de la platine, le plateau tournant du microscope, en degrés.
```

## `view.plate_nm`

```{setting} view.plate_nm
:without: pas de lame auxiliaire
Une lame auxiliaire se glisse dans le microscope et décale toutes les couleurs. Ce nombre est son retard, en nanomètres : 530 est la lame rouge habituelle. Deux nombres, comme `[0, 1600]`, font un coin de quartz, dont le retard grandit d’un bord à l’autre.
```

## `view.defocus_um`

```{setting} view.defocus_um
:without: 5.5
Distance à la meilleure mise au point, en micromètres. Une ligne claire, la ligne de Becke, borde alors les grains ; elle passe de l’autre côté du bord quand le signe change.
```
