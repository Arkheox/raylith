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

Les noms des roches livrées. `rock` est ensuite prête à être coupée.

## `Rock.open`

Une roche écrite dans un fichier, YAML ou JSON.

```{call} Rock.open
path (str | Path): Où est le fichier.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

```{file} my_rock.yml
name: my_rock
mosaic: { size_um: 300 }
phases:
- { mineral: garnet, fraction: 0.15, habit: crystal, size_um: 500 }
- { mineral: quartz, fraction: rest }
```

```{run}
import raylith

rock = raylith.Rock.open("my_rock.yml")
print(rock.cut(300, 300, pixel_um=10, seed=1).minerals)
```

Le fichier ci-dessus donne une roche à deux minéraux, prête à être coupée.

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

On relit le premier minéral de la liste : `garnet`, le grenat.

## `Rock.from_dict`

La même chose à partir d’un dictionnaire Python.

```{call} Rock.from_dict
data (dict): La recette, avec les clés du fichier de roche.
catalog (Catalog | None): Un autre catalogue de minéraux. `None` prend celui de Raylith.
```

```{run}
import raylith

rock = raylith.Rock.from_dict({
    "name": "my_rock",
    "mosaic": {"size_um": 300},
    "phases": [
        {"mineral": "garnet", "fraction": 0.15, "habit": "crystal", "size_um": 500},
        {"mineral": "quartz", "fraction": "rest"},
    ],
})
print(rock.cut(300, 300, pixel_um=10, seed=1).minerals)
```

Les mêmes clés que dans un fichier, avec les accolades et les guillemets de Python.

## `Rock.to_dict`

La recette complète sous forme de dictionnaire, valeurs par défaut comprises.

```{call} Rock.to_dict
```

```{run}
import raylith

recipe = raylith.Rock("quartzite").to_dict()
print(list(recipe))
print(recipe["mosaic"])
```

La première ligne donne les parties de la recette ; la seconde en ouvre une. Ce sont les clés du [fichier de roche](../yaml/index).

## `Rock.to_yaml`

La recette complète sous forme de texte, valeurs par défaut comprises : ce qu’il faut garder à côté d’un résultat pour le refaire.

```{call} Rock.to_yaml
```

```{run}
import raylith

text = raylith.Rock("quartzite").to_yaml()
print(text[:160])
```

Voici le début du texte. Enregistrez-le dans un fichier, et `Rock.open` redonne la même roche.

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

`breaks` ajoute de longues cassures, `weathering` des taches brunes. Les grains restent à leur place.

## `Rock.vary`

Un autre échantillon de la même sorte de roche : les proportions, les tailles et l’altération changent un peu. C’est ce qui rend différentes les lames d’une série.

```{call} Rock.vary
amount (float): De combien elle change : 0.2 pour environ 20 %.
seed (int): Numéro du tirage. Le même numéro donne toujours le même résultat.
```

```{run}
import raylith

rock = raylith.Rock("granite")
for seed in (1, 2, 3):
    sample = rock.vary(0.3, seed=seed).to_dict()
    biotite = next(p for p in sample["phases"] if p.get("mineral") == "biotite")
    print(f"échantillon {seed} : {biotite['fraction']:.1%} de biotite, {biotite['size_um']:.0f} µm")
```

Trois morceaux d’un même granite : un peu plus ou un peu moins de biotite, en grains plus ou moins gros.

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

Le mica fait des rubans dans la première et la troisième lames, qui coupent les feuillets en travers. La deuxième est coupée à plat dans les feuillets : le mica n’y a plus de direction nette.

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

180 µm, c’est l’épaisseur d’une lame, 30 µm, plus les 150 µm de roche perdus par la scie.
