# Les séries d’images annotées

Pour entraîner ou essayer un programme, il faut beaucoup d’images avec leurs réponses. Un seul petit fichier suffit pour les faire.

```{picture} labelled-images
Un gabbro et un marbre de la série. De gauche à droite : lumière naturelle, lumière polarisée, minéraux, grains.
```

## À vous d’essayer

Si Raylith n’est pas encore installé :

```sh
pip install raylith
```

Enregistrez ce fichier sous le nom `series.yml`, puis tapez cette ligne, depuis le même dossier.

```{file} series.yml
version: 1
rocks: [gabbro, marble]
count: 4
seed: 7
vary: 0.2
cut: { width: 600, height: 450, pixel_um: 4 }
views:
- { mode: ppl }
- { mode: xpl, stage_deg: 20 }
output: { image: jpg, maps: [mineral, grain] }
```

```{terminal}
:listing: gabbro_7_000000
raylith run series.yml --out images
```

## Comment le lire

Voici les fichiers de la première lame : ses deux images, la carte de ses minéraux et celle de ses grains. Les cartes se posent exactement sur les images, pixel par pixel.

`count` est le nombre de lames, et `vary` change un peu la roche à chaque fois. Avec le même `seed`, vous retrouvez les mêmes images.

## Les limites

> Pas encore prouvé : qu’un programme entraîné sur ces images marche sur de vraies lames. Gardez-en de vraies pour le vérifier.
