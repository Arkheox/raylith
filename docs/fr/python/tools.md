# Listes, réglages et avancement

Les petites fonctions qui disent ce que Raylith connaît, et ce qu’il est en train de faire.

## `rocks`

Les noms des roches livrées avec Raylith.

```{call} rocks
```

## `fabrics`

Les fabriques publiées que la clé `lattice` accepte par leur nom : pour chacune, son minéral, son sens et qui l’a mesurée.

```{call} fabrics
```

```{run}
import raylith

for name, one in raylith.fabrics().items():
    print(f"{name:16} {one['mineral']:10} {one['source'].split('(')[0]}")
```

## `settings`

Tous les réglages du moteur, par groupe, chacun avec sa valeur, ses limites et son sens. Ils sont dans [les réglages](../yaml/settings).

```{call} settings
```

## `schema`

La description d’une sorte de fichier, pour les éditeurs et les programmes (JSON Schema).

```{call} schema
kind (str): `"rock"` ou `"simulation"`.
```

## `show_progress`

Montre ce que fait Raylith : chaque étape quand elle finit, et une barre pour celle en cours.

```{call} show_progress
to (function | None): Une fonction à vous qui remplace l’écran. Elle reçoit un dictionnaire.
verbose (bool): En dit plus.
quiet (bool): Rien à l’écran.
log (str | None): Un fichier où tout est écrit, avec les dates.
more (any): Des options gardées pour le journal.
```

```{run}
import raylith

with raylith.show_progress(quiet=True, log="work.log"):
    raylith.Rock("granite").cut(200, 200, pixel_um=10)
print(sum(1 for line in open("work.log")) > 0)
```

## `set_threads`

Limite le nombre de cœurs du processeur utilisés. À appeler avant le premier calcul.

```{call} set_threads
count (int): Nombre de cœurs.
```

## `RaylithError`

L’erreur que Raylith lève pour une recette, un réglage ou un argument qu’il ne peut pas utiliser. Son message dit où et pourquoi.

```{run}
import raylith

try:
    raylith.Rock("granit")
except raylith.RaylithError as error:
    print(error)
```
