# Le comptage de points

Quelle part de chaque minéral y a-t-il dans une roche ? Au microscope, on compte des points. Raylith les compte pour vous, et dit de combien le comptage se trompe.

```{picture} point-counting
300 points posés sur un granite. Chaque point prend la couleur du minéral qu’il touche.

{color}`#5b8def quartz` {color}`#4fb286 plagioclase` {color}`#c5d86d microcline` {color}`#a8622d biotite`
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
result = raylith.measure.point_count(section, 300)

for mineral, c in result["counts"].items():
    print(f"{mineral:12} comptage {c['share']:.1%} ± {c['error']:.1%}   réalité {c['true_share']:.1%}")
```

## Comment le lire

Chaque ligne est un minéral : la part que donne le comptage, sa marge, puis la vraie part. Prenons le microcline, un feldspath : {value}`result['counts']['microcline']['points']` points sur {value}`result['points']` tombent dessus, ce qui donne {value}`result['counts']['microcline']['share'] :.1%`. La vraie part, sur toute l’image, est de {value}`result['counts']['microcline']['true_share'] :.1%`.

Le nombre après ± est la marge habituelle : la vraie part tombe dedans environ 95 fois sur 100. Pour la diviser par deux, il faut quatre fois plus de points.

## Les limites

> La marge parle de cette image, pas de toute la roche. Si les grains sont gros, comptez sur plusieurs lames.
