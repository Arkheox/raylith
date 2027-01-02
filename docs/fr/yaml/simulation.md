# Le fichier de simulation

Une simulation fait une série de lames à partir d’un seul fichier : quelles roches, combien, quelles images, et quoi écrire avec. [Le guide des images annotées](../guides/labelled-images) en montre une du début à la fin.

```{file} series.yml
version: 1
rocks: [granite, basalt]
count: 4
seed: 3
cut: { width: 400, height: 300, pixel_um: { between: [4, 8] } }
views:
- { mode: ppl }
- { mode: xpl, stage_deg: [0, 45] }
camera: { noise: 0.006, blur_um: 0.7 }
output:
  maps: [mineral, grain]
  stats: true
  measures: { point_count: { points: 300 } }
```

```{terminal}
:listing: granite_3_000000
raylith run series.yml --out images
```

## Une valeur tirée au hasard pour chaque lame

Là où une clé accepte un nombre, vous pouvez souvent écrire `{ between: [4, 8] }` : chaque lame prend alors sa propre valeur entre les deux, gardée dans le fichier `manifest`. Après un arrêt, relancez la même commande : la série reprend où elle en était.

```{manifest}
```
