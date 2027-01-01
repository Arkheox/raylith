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

La plupart ont été réglés à l’œil, en regardant des photos de vraies lames. L’unité est dans le nom : `_um` pour les micromètres, `_deg` pour les degrés, `_rad` pour les radians. Une noirceur est une densité optique (logarithme naturel). Un bruit va d’environ -1 à 1. Quand un réglage a deux parties, la première est fixe et la seconde est multipliée par un tirage au hasard, sauf s’il dit autre chose.

```{settings}
```
