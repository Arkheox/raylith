# Le nom de la roche

Beaucoup de roches se nomment d’après la part de quelques minéraux. Raylith mesure ces parts et donne le nom que donne le diagramme habituel.

```{picture} rock-name
Le même granite, une couleur pour chaque minéral.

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
result = raylith.measure.rock_name(section)

print("nom :", result["name"])
shares = result["shares"]
print(f"quartz             {shares['quartz']:.0%}")
print(f"feldspath alcalin  {shares['alkali_feldspar']:.0%}")
print(f"plagioclase        {shares['plagioclase']:.0%}")
```

## Comment le lire

On laisse la biotite de côté, et on recalcule les parts pour que le quartz, le feldspath alcalin (ici, le microcline) et le plagioclase fassent 100 % à eux trois. Ici, les trois sont presque égaux : la roche tombe dans le domaine des monzogranites, une sorte de granite.

Ce diagramme, appelé QAPF, est celui des géologues pour les roches refroidies en profondeur. Pour une lave, écrivez `scheme="volcanic"` ; pour un grès, `scheme="folk"`. Raylith donne les noms en anglais.

```{picture} triangle
```

## Les limites

> C’est le nom de cette lame. Le diagramme qui convient à la roche, c’est vous qui le choisissez : Raylith ne le devine pas.
