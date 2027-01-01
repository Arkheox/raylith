# La lame et le microscope

Ces clés ne sont pas dans le fichier de roche : elles vont dans un fichier de simulation, dans la commande `raylith render`, et dans les fonctions `Rock.cut` et `ThinSection.image`.

## `cut.thickness_um`

```{setting} cut.thickness_um
Épaisseur de la lame, en micromètres. 30 est la règle : le quartz est alors gris à blanc.
```

## `cut.seed`

```{setting} cut.seed
Tirage des grains. Le même numéro donne toujours la même image.
```

## `view.mode`

```{setting} view.mode
`ppl`, la lumière naturelle ; `xpl`, la lumière polarisée et analysée ; `rl`, la lumière réfléchie.
```

## `view.stage_deg`

```{setting} view.stage_deg
Angle de la platine, en degrés.
```

## `view.plate_nm`

```{setting} view.plate_nm
Retard d’une lame auxiliaire, en nanomètres. `[0, 1600]` est un coin de quartz.
```

## `view.defocus_um`

```{setting} view.defocus_um
Distance à la meilleure mise au point, en micromètres. La ligne claire de Becke va d’un côté d’un bord, puis de l’autre. La valeur habituelle est 5.5.
```
