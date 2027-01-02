# Les réglages du moteur

Tous les nombres qui font les images et qui n’appartiennent pas à un minéral sont ici. Ne changez que ce qu’il vous faut, dans la partie `settings` d’un fichier de roche.

```{file} my_rock.yml
:mark: "settings"
name: my_rock
mosaic: { size_um: 400 }
settings: { light: { lamp: halogen }, sensor: { read_noise: 0 } }
phases:
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 350 }
- { mineral: quartz, fraction: rest }
```

La plupart ont été réglés à l’œil, en regardant des photos de vraies lames.

## Les mots à connaître

- **Unité :** elle est dans le nom. `_um` veut dire micromètres (1000 µm font un millimètre), `_nm` nanomètres, `_deg` degrés, `_rad` radians (un radian fait environ 57 degrés), `_px` pixels.
- **Taille de grain :** une longueur donnée « en tailles de grain » est divisée par la taille du grain. 0.5 est la moitié du grain.
- **Noirceur :** la force avec laquelle une chose arrête la lumière. 0 laisse tout passer, 0.7 en arrête la moitié, 2.3 en arrête les neuf dixièmes.
- **Bruit :** un relief tiré au hasard, qui monte et descend d’un point à l’autre de l’image, à peu près entre -1 et 1. Il sert à placer les taches, les fissures et la poussière.
- **Niveau de bruit :** la hauteur de ce relief où une chose apparaît. Plus il est haut, plus la chose est rare. Quand il y en a deux, la chose commence au premier et elle est entière au second.
- **Part fixe, part au hasard :** la première est la même partout ; la seconde est multipliée par un nombre tiré au hasard, puis ajoutée.

```{settings}
```
