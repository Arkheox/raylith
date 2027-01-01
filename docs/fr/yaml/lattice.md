# Les cristaux alignés

`lattice` est la liste des familles de cristaux tournés de la même façon. Les images sont en lumière polarisée, avec la lame auxiliaire de 530 nm, qui donne une couleur à chaque direction : une roche sans fabrique les montre toutes.

## `phases.lattice`

```{setting} phases.lattice
Des familles écrites une par une, ou le nom d’une fabrique publiée (`raylith list fabrics`).
```

## `phases.lattice.axis`

```{setting} phases.lattice.axis
Axe du cristal que l’on pose : `a`, `a*`, `b`, `c`, `c*` ou `[x, y, z]`.
```

## `phases.lattice.along`

```{setting} phases.lattice.along
Où il va : `lineation`, la linéation ; `pole`, en travers de la foliation ; `side`, dans la foliation et en travers de la linéation ; ou `[x, y, z]`.
```

## `phases.lattice.angle_deg`

```{setting} phases.lattice.angle_deg
Angle entre l’axe et cette direction, en degrés : 90 étale les axes dans un plan (une guirlande).
```

## `phases.lattice.spread_deg`

```{setting} phases.lattice.spread_deg
Dispersion autour de cette direction, en degrés.
```

## `phases.lattice.share`

```{setting} phases.lattice.share
Part des cristaux qui sont dans la famille. Les autres sont tournés au hasard.
```

## `phases.lattice.then.axis`

```{setting} phases.lattice.then.axis
Un deuxième axe, pour que le cristal ne tourne plus librement autour du premier.
```

## `phases.lattice.then.along`

```{setting} phases.lattice.then.along
Où va ce deuxième axe, d’aussi près que le premier le permet.
```

## `phases.lattice.euler_deg`

```{setting} phases.lattice.euler_deg
Angles mesurés par EBSD, tirés un par cristal. `raylith ebsd measured.ctf Quartz` les écrit à partir d’un fichier.
```

## `phases.lattice.quaternions`

```{setting} phases.lattice.quaternions
Les mêmes orientations, écrites en quaternions `[w, x, y, z]` au lieu de trois angles. Ils tournent le cristal vers la lame, comme dans MTEX ; si votre programme fait l’inverse, changez le signe de x, y et z. Ici, y descend, comme dans l’image : `raylith.flip_y` convertit ceux de MTEX, où il monte.
```
