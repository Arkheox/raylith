# Simulation : des milliers de lames

Une simulation dit quelles roches couper, combien de fois, et quoi écrire. Son fichier est expliqué dans [le guide des images annotées](../guides/labelled-images).

## `Simulation`

Une simulation à partir d’un dictionnaire. `simulation[i]` calcule une seule lame : elle peut donc nourrir un programme directement, sans fichier.

```{call} Simulation
data (dict): Les clés d’un fichier de simulation.
folder (str | Path): D’où partent les chemins des fichiers de roche.
```

```{run}
import raylith

simulation = raylith.Simulation({
    "rocks": ["granite", "gabbro"], "count": 6, "seed": 1,
    "cut": {"width": 200, "height": 200, "pixel_um": 8},
    "views": [{"mode": "ppl"}, {"mode": "xpl", "stage_deg": 20}],
})
sample = simulation[1]
print(len(simulation), sample.name, len(sample.images), list(sample.maps))
```

Six lames sont prévues. Celle de rang 1 est un gabbro, avec deux images et deux cartes : les minéraux et les grains.

## `Simulation.open`

Une simulation écrite dans un fichier, YAML ou JSON. Les chemins qu’il contient partent de son dossier.

```{call} Simulation.open
path (str | Path): Où est le fichier.
```

```{file} series.yml
version: 1
rocks: [granite, gabbro]
count: 4
seed: 1
cut: { width: 200, height: 200, pixel_um: 8 }
views:
- { mode: ppl }
```

```{run}
import raylith

simulation = raylith.Simulation.open("series.yml")
print(len(simulation), simulation[0].name)
```

Quatre lames sont prévues. Seule la première a été calculée, pour lire son nom.

## `Simulation.from_yaml`

La même chose à partir d’un texte.

```{call} Simulation.from_yaml
text (str): La simulation, comme elle serait dans le fichier.
folder (str | Path): D’où partent les chemins des fichiers de roche.
```

```{run}
import raylith

simulation = raylith.Simulation.from_yaml("""
rocks: [marble]
count: 2
cut: { width: 200, height: 200, pixel_um: 8 }
views: [{ mode: ppl }]
""")
print([sample.name for sample in simulation])
```

Le nom d’une lame contient sa roche, le `seed` de la série, puis son rang, compté à partir de 0.

## `Simulation.to_yaml`

La simulation complète sous forme de texte, valeurs par défaut comprises.

```{call} Simulation.to_yaml
```

```{run}
import raylith

simulation = raylith.Simulation.open("series.yml")
print(simulation.to_yaml()[:220])
```

Voici le début du texte : ce que vous avez écrit, et les valeurs par défaut que vous n’avez pas écrites.

## `Simulation.run`

Écrit toutes les lames dans un dossier. Relancée, elle continue où elle s’était arrêtée. Elle donne le nombre de lames faites.

```{call} Simulation.run
out (str | Path): Dossier où tout est écrit.
progress (function | None): Appelée après chaque lame, avec le nombre fait et le total.
seconds (float | None, s): S’arrête après ce temps.
```

```{run}
import raylith
from pathlib import Path

simulation = raylith.Simulation.open("series.yml")
print(simulation.run("out"), "lames")
print(sorted(p.name for p in Path("out").iterdir()))
```

`images`, `mineral` et `grain` sont des dossiers, avec un fichier pour chaque lame. `manifest.jsonl` contient une ligne par lame, avec tout ce qui l’a faite ; `labels.json`, le numéro de chaque minéral dans les cartes. `rocks` et `simulation.yml` gardent les recettes utilisées.

## `Sample`

Une lame d’une simulation : ce que donne `simulation[i]`.

```{call} Sample
name (str): Son nom, utilisé pour les fichiers.
rock (str): Nom de sa roche.
images (list): Ses images, une pour chaque vue.
maps (dict): Ses cartes exactes, par nom.
grains (dict | None): Son tableau de grains, si la simulation le demande.
stats (dict | None): Son résumé, dans le même cas.
settings (dict): Tout ce qui l’a faite, pour la refaire.
measures (dict): Ses mesures.
figures (list): Ses figures d’interférence.
```

```{run}
import raylith

sample = raylith.Simulation.open("series.yml")[1]
print(sample.name, sample.rock)
print(sample.images[0].shape, sample.maps["mineral"].shape)
```

L’image et la carte ont la même hauteur et la même largeur : un pixel de l’une est le même pixel de l’autre.
