# Les cristaux alignés

Dans une roche étirée, beaucoup de cristaux finissent par pointer dans la même direction : c’est ce que les géologues appellent une fabrique. `lattice` est la liste de ces familles de cristaux. Sur les images, en lumière polarisée, une lame auxiliaire donne une couleur à chaque direction : plus les cristaux sont alignés, moins il y a de couleurs.

## `phases.lattice`

```{setting} phases.lattice
:without: les cristaux sont tournés au hasard, ou comme le dit `placement.alignment`
Des familles écrites une par une, ou le nom d’une fabrique déjà mesurée par des géologues (`raylith list fabrics` donne ces noms).
```

## `phases.lattice.axis`

```{setting} phases.lattice.axis
:without: aucune : à écrire, sauf si la famille contient des orientations mesurées
L’axe du cristal que l’on dirige : `a`, `a*`, `b`, `c`, `c*`, ou trois nombres `[x, y, z]`.
```

## `phases.lattice.along`

```{setting} phases.lattice.along
:without: aucune : à écrire avec `axis`
La direction de la roche où il pointe. `lineation` : le long de l’étirement. `pole` : en travers des feuillets. `side` : dans les feuillets, en travers de l’étirement. Ou trois nombres `[x, y, z]`.
```

## `phases.lattice.angle_deg`

```{setting} phases.lattice.angle_deg
Angle entre l’axe et cette direction, en degrés. 0 le met le long de cette direction ; 90 étale les axes dans le plan qui la coupe à angle droit, ce que l’on appelle une guirlande.
```

## `phases.lattice.spread_deg`

```{setting} phases.lattice.spread_deg
De combien les cristaux s’écartent de cette direction, en degrés. Un petit nombre les aligne tous.
```

## `phases.lattice.share`

```{setting} phases.lattice.share
Part des cristaux qui sont dans la famille. Les autres sont tournés au hasard.
```

## `phases.lattice.then.axis`

```{setting} phases.lattice.then.axis
Un deuxième axe à diriger. Avec un seul, le cristal peut encore tourner autour de lui, comme une roue ; le deuxième le bloque.
```

## `phases.lattice.then.along`

```{setting} phases.lattice.then.along
La direction de la roche où pointe ce deuxième axe, autant que le premier le permet.
```

## `phases.lattice.euler_deg`

```{setting} phases.lattice.euler_deg
:without: aucune
Des orientations mesurées sur une vraie roche, par exemple par EBSD, une mesure au microscope électronique. Chaque cristal en reçoit une, tirée au hasard. `raylith ebsd measured.ctf Quartz` les écrit à partir d’un fichier de mesures.
```

## `phases.lattice.quaternions`

```{setting} phases.lattice.quaternions
:without: aucune
Les mêmes orientations, écrites avec quatre nombres `[w, x, y, z]`, un quaternion, au lieu de trois angles. Comme dans le programme MTEX, ils disent comment passer du cristal à la lame ; si votre programme fait l’inverse, changez le signe de x, y et z. Ici, y descend, comme dans une image. Dans MTEX, il monte : `raylith.flip_y` fait la conversion.
```
