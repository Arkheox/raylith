# La roche entière

Ces clés concernent tous les grains.

## `version`

```{setting} version
Version du format, toujours 1. On peut ne pas l’écrire.
```

## `name`

```{setting} name
Nom de la roche. Il sert à nommer les fichiers écrits par une simulation.
```

## `settings`

```{setting} settings
:without: ceux de Raylith
Les nombres du moteur qui changent pour cette roche, groupe par groupe : ici, l’indice de réfraction de la résine qui tient la lame. Ils sont tous dans [les réglages du moteur](settings).
```

## `minerals`

```{setting} minerals
:without: le catalogue tel qu’il est
Les entrées du catalogue qui changent pour cette roche : ici, les fractures du grenat. `raylith show garnet` affiche ce que l’on peut changer.
```
