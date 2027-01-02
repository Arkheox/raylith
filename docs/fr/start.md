# Premiers pas

Installer Raylith, écrire une roche, faire ses images. Trois étapes, et rien à programmer.

## Installer

Raylith a besoin de Python, version 3.10 ou plus récente. Sous Windows, Python se prend sur [python.org](https://www.python.org/downloads/) : pendant son installation, cochez la case qui ajoute Python au PATH.

Ouvrez un terminal. Sous Windows, appuyez sur la touche Windows, tapez `cmd`, puis appuyez sur Entrée. Copiez cette ligne, collez-la, et appuyez sur Entrée.

```sh
pip install raylith
```

## À la souris

Cette ligne ouvre [le studio](guides/studio) dans votre navigateur. Vous choisissez une roche, vous la réglez, vous la regardez. Rien à écrire.

```sh
raylith studio
```

## Avec un fichier

Une roche s’écrit dans un court fichier texte. Celle-ci contient 12 % de biotite, 35 % de plagioclase, et du quartz pour le reste. Enregistrez-la sous le nom `my_rock.yml`.

```{file} my_rock.yml
name: my_rock
mosaic: { size_um: 500 }
phases:
- { mineral: biotite, fraction: 0.12, habit: crystal, size_um: 450 }
- { mineral: plagioclase, fraction: 0.35, habit: crystal, size_um: 700 }
- { mineral: quartz, fraction: rest }
```

Dans le terminal, allez dans le dossier du fichier, puis tapez cette ligne.

```{terminal}
:made: Fichiers créés
raylith render my_rock.yml --out images
```

Voici les deux images : la lumière naturelle, puis la lumière polarisée.

```{images}
images/my_rock_ppl_0.png = lumière naturelle
images/my_rock_xpl_0.png = lumière polarisée
```

Changez un nombre dans le fichier, retapez la ligne, et regardez. Chaque clé est expliquée dans [le fichier de roche](yaml/index).

## En Python

La même roche, pour ceux qui programment.

```{run}
:images: plain.png = lumière naturelle; crossed.png = lumière polarisée
import raylith
from PIL import Image

rock = raylith.Rock.open("my_rock.yml")
section = rock.cut(640, 480, pixel_um=5, seed=1)

Image.fromarray(section.image("ppl")).save("plain.png")
Image.fromarray(section.image("xpl", stage_deg=20)).save("crossed.png")
print(section.minerals)
```

Raylith affiche les minéraux de la lame, sous leur nom anglais.

## En cas d’erreur

Raylith refuse un fichier qu’il ne comprend pas, avant de calculer, et dit où regarder. Ses messages sont en anglais. Ici, le nom du minéral est mal écrit.

```{refused} my_rock.yml
biotite -> biotit
```
