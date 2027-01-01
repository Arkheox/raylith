# The simulation file

A simulation makes a series of sections from one file: which rocks, how many, which images, and what to write with them. [The guide on labelled images](../guides/labelled-images) shows one from start to finish.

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

## A value drawn for each section

Where a key accepts a number, you can often write `{ between: [4, 8] }`: each section then takes its own value between the two, kept in the `manifest` file. Run the same command again after a stop, and the series goes on where it was.

```{manifest}
```
