# `phases.size_um`

**Taille des grains.** La plus grande dimension d’un grain habituel de ce minéral.

```{key} phases.size_um
:unit: µm
:allowed: tout nombre supérieur à 0
:where: dans chaque minéral de la liste `phases`
:studio: curseur « Taille des grains », de 5 à 5000 µm
```

## Comment l’écrire

```{file} my_rock.yml
:mark: "size_um: 350"
name: my_rock
mosaic: { size_um: 200 }
phases:
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 350 }
- { mineral: quartz, fraction: rest }
```

## Ce qu’elle change

La même roche, au même endroit de l’échantillon. Seule cette clé change.

```{compare} size_um
:values: 150 350 800
```

## Ce qu’il faut savoir

Les tailles s’écrivent en micromètres : 1000 µm font un millimètre. Un grain de 350 µm se voit à peine à l’œil nu.

C’est la taille du grain dans la roche, pas dans l’image. La lame coupe la plupart des grains loin de leur milieu : beaucoup paraissent donc plus petits que le nombre écrit. C’est vrai aussi d’une vraie lame mince.

Les grains ne sont pas tous pareils : autour de cette taille, `shape.size_spread` dit à quel point ils sont inégaux.

:::{attention}
Avec `habit: mosaic`, cette clé n’a pas d’effet. Ces grains remplissent la place laissée par les autres, et prennent la taille écrite dans `mosaic.size_um`.
:::

## En Python

```{run}
import raylith

rock = raylith.Rock.open("my_rock.yml")

phases = rock.to_dict()["phases"]
phases[0]["size_um"] = 800
bigger = rock.replace(phases=phases)
```

## Dans le terminal

```{terminal}
:made: Fichiers créés
raylith render my_rock.yml --mode ppl xpl --out images
```

Changez le nombre dans le fichier, puis retapez la commande. L’option `--set` ne peut pas changer les minéraux de la liste.

## En cas d’erreur

Raylith refuse le fichier avant de calculer, et dit où regarder. Ses messages sont en anglais.

Une taille nulle ou négative.

```{refused}
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 0 }
```

Le nom de la clé est mal écrit.

```{refused}
- { mineral: hornblende, fraction: 0.3, habit: crystal, sizeum: 350 }
```
