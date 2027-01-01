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

## `Simulation.open`

Une simulation écrite dans un fichier, YAML ou JSON. Les chemins qu’il contient partent de son dossier.

```{call} Simulation.open
path (str | Path): Où est le fichier.
```

## `Simulation.from_yaml`

La même chose à partir d’un texte.

```{call} Simulation.from_yaml
text (str): La simulation, comme elle serait dans le fichier.
folder (str | Path): D’où partent les chemins des fichiers de roche.
```

## `Simulation.to_yaml`

La simulation complète sous forme de texte, valeurs par défaut comprises.

```{call} Simulation.to_yaml
```

## `Simulation.run`

Écrit toutes les lames dans un dossier. Relancée, elle continue où elle s’était arrêtée. Elle donne le nombre de lames faites.

```{call} Simulation.run
out (str | Path): Dossier où tout est écrit.
progress (function | None): Appelée après chaque lame, avec le nombre fait et le total.
seconds (float | None, s): S’arrête après ce temps.
```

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
