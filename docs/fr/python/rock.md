# Rock : lire, changer, couper

Un `Rock` est une recette : des minéraux, des proportions, des tailles et des textures. On le coupe pour obtenir une lame mince.

## `Rock`

Une roche livrée avec Raylith, par son nom. `raylith.rocks()` donne les noms.

```{call} Rock
name (str): Nom de la roche.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

```{run}
import raylith

print(raylith.rocks())
rock = raylith.Rock("granite")
```

## `Rock.open`

Une roche écrite dans un fichier, YAML ou JSON.

```{call} Rock.open
path (str | Path): Où est le fichier.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

## `Rock.from_yaml`

La même chose à partir d’un texte, quand votre programme écrit lui-même la recette.

```{call} Rock.from_yaml
text (str): La recette, comme elle serait dans le fichier.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

```{run}
import raylith

rock = raylith.Rock.from_yaml("""
name: my_rock
mosaic: { size_um: 300 }
phases:
- { mineral: garnet, fraction: 0.15, habit: crystal, size_um: 500 }
- { mineral: quartz, fraction: rest }
""")
print(rock.to_dict()["phases"][0]["mineral"])
```

## `Rock.from_dict`

La même chose à partir d’un dictionnaire Python.

```{call} Rock.from_dict
data (dict): La recette, avec les clés du fichier de roche.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

## `Rock.to_dict`

La recette complète sous forme de dictionnaire, valeurs par défaut comprises.

```{call} Rock.to_dict
```

## `Rock.to_yaml`

La recette complète sous forme de texte, valeurs par défaut comprises : ce qu’il faut garder à côté d’un résultat pour le refaire.

```{call} Rock.to_yaml
```

## `Rock.replace`

La même roche avec quelques clés changées. Les groupes, comme `damage`, sont complétés ; les listes, comme `phases`, sont remplacées en entier. La première roche ne change pas.

```{call} Rock.replace
changes (any): Des clés du fichier de roche, et leurs nouvelles valeurs.
```

```{run}
:images: sound.png = le granite de Raylith; broken.png = le même, cassé et altéré
import raylith
from PIL import Image

rock = raylith.Rock("granite")
broken = rock.replace(damage={"breaks": 0.8, "weathering": 0.6})

for name, one in {"sound": rock, "broken": broken}.items():
    Image.fromarray(one.cut(480, 360, pixel_um=8, seed=1).image("ppl")).save(f"{name}.png")
```

## `Rock.vary`

Un autre échantillon de la même sorte de roche : les proportions, les tailles et l’altération changent un peu. C’est ce qui rend différentes les lames d’une série.

```{call} Rock.vary
amount (float): De combien elle change : 0.2 pour environ 20 %.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
```

## `Rock.cut_three`

Trois lames coupées dans un même bloc, à angle droit : `[dessus, devant, côté]`. La première est celle que `Rock.cut` donne avec les mêmes valeurs.

```{call} Rock.cut_three
width (int): Largeur de l’image, en pixels.
height (int): Hauteur de l’image, en pixels.
depth_um (float | None, µm): Hauteur du bloc de roche autour de la lame. `None` en prend une habituelle, selon la taille de l’image.
pixel_um (float, µm): Côté d’un pixel dans la roche.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
thickness_um (float, µm): Épaisseur de la lame.
supersample (int): Rayons de lumière sur chaque côté d’un pixel. Plus il y en a, plus l’image est lisse, et plus c’est long.
```

```{run}
:images: top.png = la lame habituelle; front.png = le devant du bloc; side.png = son côté
import raylith
from PIL import Image

slides = raylith.Rock("mica_schist").cut_three(300, 300, pixel_um=5, seed=14)
for name, slide in zip(("top", "front", "side"), slides):
    Image.fromarray(slide.image("ppl")).save(f"{name}.png")
```

## `Rock.cut_series`

Plusieurs lames parallèles coupées dans un même bloc, l’une sous l’autre, comme des coupes en série. Un cristal garde son numéro d’une lame à la suivante.

```{call} Rock.cut_series
width (int): Largeur de l’image, en pixels.
height (int): Hauteur de l’image, en pixels.
slides (int): Nombre de lames.
gap_um (float, µm): Roche perdue entre deux lames.
pixel_um (float, µm): Côté d’un pixel dans la roche.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
thickness_um (float, µm): Épaisseur de la lame.
supersample (int): Rayons de lumière sur chaque côté d’un pixel. Plus il y en a, plus l’image est lisse, et plus c’est long.
```

```{run}
:images: slide_0.png = la première lame; slide_1.png = 180 µm plus bas; slide_2.png = encore 180 µm plus bas
import raylith
from PIL import Image

slides = raylith.Rock("granite").cut_series(300, 300, slides=3, gap_um=150, pixel_um=8, seed=1)
for k, slide in enumerate(slides):
    Image.fromarray(slide.image("xpl", stage_deg=20)).save(f"slide_{k}.png")
```
