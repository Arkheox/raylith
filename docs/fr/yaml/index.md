# Le fichier de roche (YAML)

Une roche est un court fichier texte, dans un format appelé YAML. Voici toutes les clés qu’il peut contenir, chacune avec ses images.

```{file} my_rock.yml
:mark: "size_um: 350"
name: my_rock
mosaic: { size_um: 200 }
phases:
- { mineral: hornblende, fraction: 0.3, habit: crystal, size_um: 350 }
- { mineral: quartz, fraction: rest }
```

Seuls `name`, `mosaic` et `phases` sont obligatoires. Les longueurs sont en micromètres (`_um`), les angles en degrés (`_deg`), et les parts vont de 0 à 1. Un nom avec un point, comme `mosaic.size_um`, désigne la clé `size_um` à l’intérieur de `mosaic`.

## Changer une clé

Dans le terminal, sans toucher au fichier :

```{terminal}
raylith render my_rock.yml --set mosaic.size_um=500 --out images
```

En Python, `replace` donne la même roche avec ce que vous changez :

```{run}
import raylith

rock = raylith.Rock.open("my_rock.yml")
coarser = rock.replace(mosaic={"size_um": 500})
print(coarser.to_dict()["mosaic"]["size_um"])
```

La taille des grains vaut maintenant 500 ; le fichier, lui, n’a pas changé.

## Toutes les clés

```{keys}
:without: settings
:order: mosaic phases foliation damage
```

```{toctree}
:hidden:

rock
mosaic
foliation
damage
phases
phases-size_um
placement
composition
alteration
inside
inclusions
coated
lattice
slide
settings
```
