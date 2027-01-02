# ThinSection : les cartes exactes

Chaque carte est un tableau de la même forme que l’image : ce qui est vraiment là, pixel par pixel. C’est avec cela que l’on entraîne un programme, ou que l’on vérifie ses réponses. Dans ces cartes, `NaN` veut dire qu’il n’y a pas de valeur à cet endroit.

## Six cartes d’une même roche

La même lame à chaque fois. [`raylith.color_map`](image) change une carte en image.

```{run}
:images: mineral.png = `mineral_map`; grain.png = `grain_map`; distance.png = `distance_map`; retardation.png = `retardation_map`; extinction.png = `extinction_map`; twin.png = `twin_map`
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
for name in ("mineral", "grain", "distance", "retardation", "extinction", "twin"):
    Image.fromarray(raylith.color_map(section, name, legend=False)).save(f"{name}.png")
```

## `ThinSection.mineral_map`

Quel minéral : son rang dans `section.minerals`.

```{call} ThinSection.mineral_map
```

```{run}
:images: mineral.png = une couleur pour chaque minéral
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
minerals = section.mineral_map()
names = list(section.minerals)

for name in ("quartz", "biotite"):
    share = (minerals == names.index(name)).mean()
    print(f"{name:8} {share:.1%}")

Image.fromarray(raylith.color_map(section, "mineral", legend=False)).save("mineral.png")
```

La part d’un minéral est simplement la part des pixels qui portent son rang.

## `ThinSection.grain_map`

Quel grain : son numéro, 0 dans les pores et les bulles.

```{call} ThinSection.grain_map
```

```{run}
:images: grain.png = une couleur pour chaque grain
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
grains = section.grain_map()
numbers, pixels = np.unique(grains[grains > 0], return_counts=True)

print(len(numbers), "grains")
print(f"le plus gros couvre {pixels.max() / grains.size:.1%} de l'image")

Image.fromarray(raylith.color_map(section, "grain", legend=False)).save("grain.png")
```

Tous les pixels d’un grain portent le même numéro : compter les numéros, c’est compter les grains.

## `ThinSection.particle_map`

La même, où chaque fragment de roche compte comme un seul grain.

```{call} ThinSection.particle_map
```

```{run}
:images: particle.png = une couleur pour chaque morceau
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("lithic_sandstone").cut(480, 360, pixel_um=5, seed=1)
crystals = len(np.unique(section.grain_map()))
pieces = len(np.unique(section.particle_map()))
print(f"{crystals} cristaux, {pieces} morceaux")

Image.fromarray(raylith.color_map(section, "particle", legend=False)).save("particle.png")
```

Ce grès contient des morceaux d’autres roches. Chaque morceau est fait de nombreux cristaux, mais c’est un seul grain de sable : ici, il compte une fois.

## `ThinSection.structure_map`

De quoi la roche est faite : 0 pores et bulles, 1 grains, 2 matrice ou ciment, 3 fissures.

```{call} ThinSection.structure_map
```

```{run}
:images: structure.png = bleu pour les pores, orange pour les grains, gris pour le ciment
import raylith
from PIL import Image

section = raylith.Rock("sandstone").cut(480, 360, pixel_um=5, seed=1)
structure = section.structure_map()
for number, name in enumerate(("pores", "grains", "ciment", "fissures")):
    print(f"{name:9} {(structure == number).mean():.1%}")

Image.fromarray(raylith.color_map(section, "structure", legend=False)).save("structure.png")
```

Les quatre parts, mises ensemble, font toute l’image.

## `ThinSection.boundary_map`

Pixels qui touchent un autre grain, des deux côtés de chaque contact.

```{call} ThinSection.boundary_map
```

```{run}
:images: boundary.png = en noir, les pixels qui touchent un autre grain
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
touching = section.boundary_map()
print(f"{touching.mean():.1%} des pixels touchent un contact")

Image.fromarray(raylith.color_map(section, "boundary", legend=False)).save("boundary.png")
```

La carte contient `True` ou `False`, vrai ou faux. Écartez ces pixels quand vous ne voulez que l’intérieur des grains.

## `ThinSection.outline_map`

Les mêmes contacts, larges d’un seul pixel.

```{call} ThinSection.outline_map
```

```{run}
:images: outline.png = les mêmes contacts, dessinés d’un trait fin
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
lines = section.outline_map()
print(f"{lines.mean():.1%} des pixels dessinent les contacts")

Image.fromarray(raylith.color_map(section, "outline", legend=False)).save("outline.png")
```

Il y a moins de pixels que dans `boundary_map`, car un seul côté de chaque contact est gardé. C’est celle qu’il faut poser sur une image.

## `ThinSection.distance_map`

Distance au contact entre grains le plus proche, en micromètres.

```{call} ThinSection.distance_map
```

```{run}
:images: distance.png = sombre au milieu des grains, clair aux contacts
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
distance = section.distance_map()
print(f"{2 * distance.max():.0f} µm")

Image.fromarray(raylith.color_map(section, "distance", legend=False)).save("distance.png")
```

La plus grande valeur, doublée, est la largeur du plus grand disque qui tient dans un grain.

## `ThinSection.thickness_map`

Épaisseur de la lame, en micromètres.

```{call} ThinSection.thickness_map
```

```{run}
:images: thickness.png = clair là où la lame est plus épaisse
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
thickness = section.thickness_map()
print(f"de {thickness.min():.1f} à {thickness.max():.1f} µm")

Image.fromarray(raylith.color_map(section, "thickness", legend=False)).save("thickness.png")
```

On a demandé 30 µm. Comme dans un vrai atelier, le polissage use un peu plus la lame à certains endroits.

## `ThinSection.purity_map`

Part de la matière, derrière chaque pixel, qui appartient à son grain, de 0 à 1. Là où elle est basse, un contact traverse le pixel : aucune réponse unique n’y est juste.

```{call} ThinSection.purity_map
```

```{run}
:images: purity.png = sombre là où un contact traverse l’épaisseur
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
purity = section.purity_map()
print(f"{(purity < 0.9).mean():.1%} des pixels contiennent deux grains")

Image.fromarray(raylith.color_map(section, "purity", legend=False)).save("purity.png")
```

Les contacts sont rarement verticaux. À ces pixels, la lumière traverse deux grains, l’un au-dessus de l’autre.

## `ThinSection.birefringence_map`

Biréfringence du cristal tel qu’il est coupé. `NaN` s’il est opaque.

```{call} ThinSection.birefringence_map
```

```{run}
:images: birefringence.png = clair là où la biréfringence est forte
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("gabbro").cut(480, 360, pixel_um=8, seed=1)
birefringence = section.birefringence_map()
print(f"au plus {np.nanmax(birefringence):.3f}")

Image.fromarray(raylith.color_map(section, "birefringence", legend=False)).save("birefringence.png")
```

Deux cristaux d’un même minéral peuvent différer, car chacun est coupé dans sa propre direction.

## `ThinSection.retardation_map`

Retard que prend un rayon de lumière sur l’autre en traversant le grain, en nanomètres : c’est lui qui donne la couleur en lumière polarisée.

```{call} ThinSection.retardation_map
```

```{run}
:images: retardation.png = clair là où le retard est fort; xpl.png = le même endroit, en lumière polarisée
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("gabbro").cut(480, 360, pixel_um=8, seed=1)
retardation = section.retardation_map()
Image.fromarray(section.image("xpl", stage_deg=20)).save("xpl.png")

print(f"au plus {np.nanmax(retardation):.0f} nm")

Image.fromarray(raylith.color_map(section, "retardation", legend=False)).save("retardation.png")
```

Sous 300 nm, un cristal paraît gris à blanc. Au-dessus, il passe au jaune, au rouge, puis au bleu : comparez avec [l’échelle de Michel-Lévy](catalog).

## `ThinSection.extinction_map`

Angle de la platine où le cristal s’éteint, de 0 à 90 degrés.

```{call} ThinSection.extinction_map
```

```{run}
:images: dark.png = platine à cet angle; bright.png = 45° plus loin
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
angle = float(section.extinction_map()[180, 240])
print(f"{angle:.0f}°")

Image.fromarray(section.image("xpl", stage_deg=angle)).save("dark.png")
Image.fromarray(section.image("xpl", stage_deg=angle + 45)).save("bright.png")
```

Regardez le grain au milieu de l’image. Il est noir à l’angle que donne la carte, et le plus clair 45° plus loin.

## `ThinSection.slow_map`

Direction de la vibration lente, de 0 à 180 degrés.

```{call} ThinSection.slow_map
```

```{run}
:images: slow.png = une couleur pour chaque direction
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
print(f"{section.slow_map()[180, 240]:.0f}°")

Image.fromarray(raylith.color_map(section, "slow", legend=False)).save("slow.png")
```

Un cristal partage la lumière en deux rayons. Voici la direction où vibre le plus lent, pour le grain du milieu.

## `ThinSection.optic_axis_map`

Où pointe l’axe optique : direction, puis plongement, en degrés.

```{call} ThinSection.optic_axis_map
```

```{run}
:images: optic_axis.png = une couleur pour chaque direction de l’axe
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
direction, dip = section.optic_axis_map()[180, 240]
print(f"direction {direction:.0f}°, plongement {dip:.0f}°")

Image.fromarray(raylith.color_map(section, "optic_axis", legend=False)).save("optic_axis.png")
```

Un plongement de 0° veut dire que l’axe est couché dans la lame ; 90°, qu’on le regarde par le bout : le grain reste alors sombre.

## `ThinSection.orientation_map`

Comment chaque cristal est tourné : trois angles d’Euler, en degrés.

```{call} ThinSection.orientation_map
```

```{run}
:images: orientation.png = une couleur pour chaque orientation
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
print(section.orientation_map()[180, 240].round())

Image.fromarray(raylith.color_map(section, "orientation", legend=False)).save("orientation.png")
```

Les trois angles phi1, Phi et phi2, dans l’ordre de Bunge, comme les écrivent les programmes d’EBSD.

## `ThinSection.quaternion_map`

La même chose en quaternions `w, x, y, z`. Ici, y descend, comme dans l’image ; `raylith.flip_y` les donne avec y qui monte, pour MTEX.

```{call} ThinSection.quaternion_map
```

```{run}
import raylith

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
turn = section.quaternion_map()[180, 240]
print(turn.round(2), f"{(turn ** 2).sum():.2f}")
```

Quatre nombres qui disent la même rotation que les trois angles. La somme de leurs carrés vaut 1. Les programmes les préfèrent, car ils n’ont pas de cas particulier.

## `ThinSection.misorientation_map`

Angle entre les cristaux des deux côtés d’un contact entre deux grains d’un même minéral, en degrés. `NaN` ailleurs.

```{call} ThinSection.misorientation_map
```

```{run}
:images: misorientation.png = les contacts, plus sombres quand l’angle est grand
import numpy as np
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=8, seed=1)
angles = section.misorientation_map()
print(f"en moyenne {np.nanmean(angles):.0f}°")

Image.fromarray(raylith.color_map(section, "misorientation", legend=False)).save("misorientation.png")
```

De petits angles, sous 15° environ, montreraient des cristaux issus d’un même grand cristal. Ici, les angles sont grands : les cristaux sont tournés au hasard.

## `ThinSection.twin_map`

Macles : 0 le cristal lui-même, 1 et 2 ses deux familles de macles, 3 les deux à la fois.

```{call} ThinSection.twin_map
```

```{run}
:images: twin.png = orange pour le cristal lui-même, d’autres couleurs pour ses macles
import raylith
from PIL import Image

section = raylith.Rock("gabbro").cut(480, 360, pixel_um=8, seed=1)
twins = section.twin_map()
plagioclase = section.mineral_map() == list(section.minerals).index("plagioclase")
print(f"{(twins[plagioclase] > 0).mean():.0%} du plagioclase est maclé")

Image.fromarray(raylith.color_map(section, "twin", legend=False)).save("twin.png")
```

Les bandes sont les macles qui rayent le plagioclase en lumière polarisée.

## `ThinSection.intergrowth_map`

Autres minéraux qui ont poussé dans les grains : 0 aucun, 1 lamelles, 2 quartz de myrmékite, 3 un minéral qui a remplacé le grain, 4 paillettes de mica blanc, 5 petits cristaux tenus dans le grain.

```{call} ThinSection.intergrowth_map
```

```{run}
:images: intergrowth.png = bleu clair là où un nouveau minéral a mangé l’ancien
import raylith
from PIL import Image

section = raylith.Rock("foliated_gabbro").cut(480, 360, pixel_um=4, seed=1)
inside = section.intergrowth_map()
print(f"{(inside == 3).mean():.0%} de l'image a été remplacé")

Image.fromarray(raylith.color_map(section, "intergrowth", legend=False)).save("intergrowth.png")
```

Le pyroxène de ce gabbro s’est changé en hornblende, à partir de ses bords et de ses fissures. 3 est le numéro des minéraux qui en remplacent un autre.

## `ThinSection.composition_map`

Composition des minéraux qui peuvent varier, avec ses changements du cœur au bord : 0.35 pour An35. `NaN` dans les autres minéraux.

```{call} ThinSection.composition_map
```

```{run}
:images: composition.png = clair là où la valeur est forte
import raylith
from PIL import Image

section = raylith.Rock("basalt").cut(480, 360, pixel_um=4, seed=1)
composition = section.composition_map()
plagioclase = composition[section.mineral_map() == list(section.minerals).index("plagioclase")]
print(f"de An{100 * plagioclase.min():.0f} à An{100 * plagioclase.max():.0f}")

Image.fromarray(raylith.color_map(section, "composition", legend=False)).save("composition.png")
```

Le cœur des grands cristaux est plus clair que leur bord : le magma a changé pendant leur croissance.

## `ThinSection.cleavage_map`

Clivages, par la noirceur qu’ils ajoutent. `cleavage_map() > 0.05` donne un masque.

```{call} ThinSection.cleavage_map
```

```{run}
:images: cleavage.png = les clivages de la calcite
import raylith
from PIL import Image

section = raylith.Rock("marble").cut(480, 360, pixel_um=8, seed=1)
lines = section.cleavage_map() > 0.05
print(f"{lines.mean():.0%} de l'image")

Image.fromarray(raylith.color_map(section, "cleavage", legend=False)).save("cleavage.png")
```

La calcite se fend selon trois plans, et ses lignes sont serrées. À 8 µm par pixel, la plupart des pixels en contiennent un morceau.

## `ThinSection.crack_map`

Fractures des cristaux et de la roche, par la noirceur qu’elles ajoutent.

```{call} ThinSection.crack_map
```

```{run}
:images: crack.png = plus sombre là où la fissure est plus sombre
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
cracks = section.crack_map() > 0.05
print(f"{cracks.mean():.1%} de l'image")

Image.fromarray(raylith.color_map(section, "crack", legend=False)).save("crack.png")
```

0.05 est la noirceur à partir de laquelle l’œil voit une ligne. Prenez un nombre plus grand pour ne garder que les larges fissures.

## `ThinSection.crushed_map`

La part de `crack_map` qui vient des contacts broyés.

```{call} ThinSection.crushed_map
```

```{run}
:images: crushed.png = seulement les contacts broyés
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
cracks, crushed = section.crack_map() > 0.05, section.crushed_map() > 0.05
print(f"{(cracks & crushed).sum() / cracks.sum():.0%} des fissures")

Image.fromarray(raylith.color_map(section, "crushed", legend=False)).save("crushed.png")
```

Dans ce granite, l’essentiel de ce qui paraît fissuré est en fait de la roche broyée entre les grains.

## `ThinSection.fracture_map`

Numéro de la fissure de chaque pixel, 0 s’il n’y en a pas. Là où des fissures se croisent, chacune continue par le chemin le plus droit.

```{call} ThinSection.fracture_map
networks (bool): Avec `True`, toutes les fissures qui se touchent n’en font qu’une.
```

```{run}
:images: fracture.png = une couleur pour chaque fissure
import raylith
from PIL import Image

section = raylith.Rock("granite").replace(damage={"breaks": 0.8, "crushed_contacts": 0}).cut(480, 360, pixel_um=8, seed=1)
cracks = section.fracture_map()
print(cracks.max(), "fissures")

Image.fromarray(raylith.color_map(section, "fracture", legend=False)).save("fracture.png")
```

Les fissures sont numérotées à partir de 1 : le plus grand numéro dit combien il y en a.

## `ThinSection.inclusion_map`

Bulles, fines inclusions plates et chapelets de magnétite, par la noirceur qu’ils ajoutent.

```{call} ThinSection.inclusion_map
```

```{run}
:images: inclusion.png = des traînées de bulles minuscules dans le quartz
import raylith
from PIL import Image

section = raylith.Rock("quartzite").cut(480, 360, pixel_um=2, seed=1)
inside = section.inclusion_map() > 0.05
print(f"{inside.mean():.1%} de l'image")

Image.fromarray(raylith.color_map(section, "inclusion", legend=False)).save("inclusion.png")
```

Les bulles sont posées sur d’anciennes fissures refermées : c’est pourquoi elles dessinent des lignes.

## `ThinSection.alteration_map`

Parties troubles des cristaux altérés et taches brunes, par la noirceur qu’ils ajoutent.

```{call} ThinSection.alteration_map
```

```{run}
:images: alteration.png = plus sombre là où la roche est plus altérée
import raylith
from PIL import Image

section = raylith.Rock("granite").cut(480, 360, pixel_um=8, seed=1)
altered = section.alteration_map() > 0.05
print(f"{altered.mean():.0%} de l'image")

Image.fromarray(raylith.color_map(section, "alteration", legend=False)).save("alteration.png")
```

Les feldspaths sont les plus troubles : l’eau les attaque en premier. Le quartz reste clair.

## `ThinSection.pore_map`

Numéro du pore de chaque pixel, 0 dans les grains.

```{call} ThinSection.pore_map
```

```{run}
:images: pore.png = une couleur pour chaque pore
import raylith
from PIL import Image

section = raylith.Rock("sandstone").cut(480, 360, pixel_um=5, seed=1)
pores = section.pore_map()
print(pores.max(), "pores")

Image.fromarray(raylith.color_map(section, "pore", legend=False)).save("pore.png")
```

Les pores sont numérotés à partir de 1. `section.pores()` donne la taille de chacun, sous le même numéro.
