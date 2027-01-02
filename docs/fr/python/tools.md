# Listes, réglages et avancement

Les petites fonctions qui disent ce que Raylith connaît, et ce qu’il est en train de faire.

## `rocks`

Les noms des roches livrées avec Raylith.

```{call} rocks
```

```{run}
import raylith

print(raylith.rocks())
```

Chacun de ces noms peut aller dans `raylith.Rock(...)`.

## `fabrics`

Les fabriques publiées que la clé `lattice` accepte par leur nom : pour chacune, son minéral, son sens et qui l’a mesurée.

```{call} fabrics
```

```{run}
import raylith

for name, one in raylith.fabrics().items():
    print(f"{name:16} {one['mineral']:10} {one['source'].split('(')[0]}")
```

Chaque ligne donne le nom à écrire, le minéral, et les auteurs des mesures.

## `settings`

Tous les réglages du moteur, par groupe, chacun avec sa valeur, ses limites et son sens. Ils sont dans [les réglages](../yaml/settings).

```{call} settings
```

```{run}
import raylith

settings = raylith.settings()
print(len(settings), settings["exposure"]["ppl"])
```

Le nombre de groupes, puis un réglage : sa valeur (`value`), sa plus petite valeur (`min`) et son sens (`about`), en anglais.

## `schema`

La description d’une sorte de fichier, pour les éditeurs et les programmes (JSON Schema).

```{call} schema
kind (str): `"rock"` ou `"simulation"`.
```

```{run}
import json
import raylith

with open("rock.schema.json", "w") as file:
    json.dump(raylith.schema("rock"), file)
print(sorted(raylith.schema("rock")["properties"]))
```

Donnez ce fichier à votre éditeur : il complète alors les clés et souligne les erreurs. La ligne affichée montre les clés principales d’une roche.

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

`True` veut dire vrai : le fichier contient bien les étapes du calcul.

## `set_threads`

Limite le nombre de cœurs du processeur utilisés. À appeler avant le premier calcul.

```{call} set_threads
count (int): Nombre de cœurs.
```

```{file} limited.py
import raylith

raylith.set_threads(2)
section = raylith.Rock("granite").cut(200, 200, pixel_um=10)
print(len(section.minerals), "minéraux")
```

```{terminal}
:prints:
python limited.py
```

Appelez-la tout en haut du programme, avant la première lame. Raylith laisse alors les autres cœurs libres pour votre autre travail, et les images ne changent pas.

## `RaylithError`

L’erreur que Raylith lève pour une recette, un réglage ou un argument qu’il ne peut pas utiliser. Son message dit où et pourquoi.

```{run}
import raylith

try:
    raylith.Rock("granit")
except raylith.RaylithError as error:
    print(error)
```

Le nom était mal écrit, et Raylith propose le bon : « roche inconnue, vouliez-vous dire granite ? »
