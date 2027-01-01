# `Rock.cut`

Construit la roche et y coupe une lame mince.

## Ce qu’il faut savoir

C’est ici que le travail se fait : les cristaux sont placés, puis coupés. Ensuite, demander à la lame une image, une carte ou un autre angle de la platine est rapide.

La même roche avec le même `seed` donne toujours la même lame, sur n’importe quel ordinateur.

## Paramètres

```{call} Rock.cut
width (int): Largeur de l’image, en pixels. Admis : 1 ou plus.
height (int): Hauteur de l’image, en pixels. Admis : 1 ou plus.
pixel_um (float, µm): Côté d’un pixel dans la roche. Le champ vu vaut `width` × `pixel_um` : 1000 pixels de 2 µm montrent 2 mm. Admis : supérieur à 0.
seed (int): Numéro de l’échantillon. Un autre numéro donne un autre morceau de la même roche. Admis : 0 ou plus.
thickness_um (float, µm): Épaisseur de la lame. 30 µm est la règle des laboratoires ; plus épaisse, les couleurs changent. Admis : supérieur à 0.
supersample (int): Rayons de lumière sur chaque côté d’un pixel : 2 fait 4 rayons. Plus il y en a, plus l’image est lisse, et plus c’est long. Admis : 1 ou plus.
direction (None | str | tuple[float, float]): Quelle face du bloc est coupée. `None` est la lame habituelle ; deux angles, en degrés, coupent en biais. Admis : `None`, `"front"`, `"side"` ou `(inclinaison, vers)`.
```

Les paramètres placés après le `*` se donnent toujours par leur nom, comme `pixel_um=4`.

## Ce qu’elle rend

`ThinSection`

La lame : on lui demande des images (`image`), des cartes exactes (`mineral_map`, `grain_map`…) et des mesures.

## Exemples

### Couper, puis regarder

```{run}
:images: plain.png = lumière naturelle; crossed.png = lumière polarisée
import raylith
from PIL import Image

rock = raylith.Rock("mica_schist")
section = rock.cut(640, 480, pixel_um=4, seed=14)

Image.fromarray(section.image("ppl")).save("plain.png")
Image.fromarray(section.image("xpl", stage_deg=20)).save("crossed.png")

print(section.mineral_map().shape)
print(section.minerals)
```

La première ligne est la taille de la carte : 480 pixels de haut, 640 de large. La seconde donne les minéraux, sous leur nom anglais.

### Voir plus ou moins de roche

Le même nombre de pixels à chaque fois ; seule leur taille change.

```{run}
:follows:
:images: pixel_2.png = `pixel_um=2` : 1 mm de large; pixel_4.png = `pixel_um=4` : 1,9 mm; pixel_8.png = `pixel_um=8` : 3,8 mm
for size in (2, 4, 8):
    section = rock.cut(480, 360, pixel_um=size, seed=14)
    Image.fromarray(section.image("xpl", stage_deg=20)).save(f"pixel_{size}.png")
```

### Changer l’épaisseur de la lame

Les mêmes cristaux. Seule l’épaisseur change, et avec elle les couleurs en lumière polarisée.

```{run}
:follows:
:images: thickness_15.png = 15 µm : trop mince; thickness_30.png = 30 µm : la règle; thickness_45.png = 45 µm : trop épaisse
dunite = raylith.Rock("dunite")
for thickness in (15, 30, 45):
    section = dunite.cut(480, 360, pixel_um=8, seed=1, thickness_um=thickness)
    Image.fromarray(section.image("xpl", stage_deg=20)).save(f"thickness_{thickness}.png")
```

### Couper une autre face

Un schiste est fait de feuillets. Coupés en travers, ils font des rubans ; coupés à plat, ils disparaissent.

```{run}
:follows:
:images: face_None.png = `None` : la lame habituelle; face_side.png = `"side"` : en travers aussi; face_front.png = `"front"` : à plat
for face in (None, "side", "front"):
    section = rock.cut(480, 360, pixel_um=5, seed=14, direction=face)
    Image.fromarray(section.image("ppl")).save(f"face_{face}.png")
```

## En cas d’erreur

Raylith lève une `RaylithError`, avec une phrase qui dit quoi corriger. Ses messages sont en anglais.

Un pixel doit avoir une taille.

```{raises}
rock.cut(640, 480, pixel_um=0)
```

L’image est trop grande pour une seule lame.

```{raises}
rock.cut(100000, 100000)
```

Cette face n’existe pas.

```{raises}
rock.cut(640, 480, direction="up")
```
