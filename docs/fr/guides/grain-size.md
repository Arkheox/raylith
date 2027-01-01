# La taille des grains

Une lame coupe presque toujours un grain à côté de son milieu. Les grains paraissent donc plus petits qu’ils ne sont. Raylith donne la taille que l’on voit, et la vraie.

```{picture} grain-size
Le même granite, une couleur pour chaque grain.
```

## À vous d’essayer

Si Raylith n’est pas encore installé :

```sh
pip install raylith
```

Enregistrez cette roche sous le nom `my_granite.yml`, puis lancez cet exemple, depuis le même dossier.

```{file} my_granite.yml
name: my_granite
mosaic: { size_um: 700 }
phases:
- { mineral: biotite, fraction: 0.07, habit: crystal, size_um: 500 }
- { mineral: plagioclase, fraction: 0.28, habit: crystal, size_um: 900 }
- { mineral: microcline, fraction: 0.33, habit: crystal, size_um: 1000 }
- { mineral: quartz, fraction: rest }
```

```{run}
import raylith

section = raylith.Rock.open("my_granite.yml").cut(1000, 750, pixel_um=10, seed=2)
result = raylith.measure.real_sizes(section)

for mineral, m in result["minerals"].items():
    size = m["diameter_um"]
    print(f"{mineral:12} sur la lame {size['seen']:.0f} µm   dans la roche {size['rock']:.0f} µm")
```

## Comment le lire

Sur la lame, un grain de quartz mesure {value}`result['minerals']['quartz']['diameter_um']['seen'] :.0f` µm en moyenne. Dans la roche, il en mesure {value}`result['minerals']['quartz']['diameter_um']['rock'] :.0f`. Les deux nombres sont justes : ils ne mesurent pas la même chose.

1000 µm font un millimètre. Sur la lame, la taille est le diamètre du disque qui couvre autant de surface que le grain ; dans la roche, celui de la boule qui a le même volume.

## Les limites

> Sur une vraie lame, personne ne peut voir la vraie taille. Raylith la connaît seulement parce qu’il a construit la roche.
