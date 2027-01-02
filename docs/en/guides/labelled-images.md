# Series of labelled images

To train or test a program, you need many images with their answers. One short file is enough to make them.

```{picture} labelled-images
A gabbro and a marble from the series. From left to right: plain light, crossed polars, the minerals, the grains.
```

## Do it yourself

If Raylith is not installed yet:

```sh
pip install raylith
```

Save this file under the name `series.yml`, then type this line, from the same folder.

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

## How to read it

Here are the files of the first section: its two images, the map of its minerals and the map of its grains. The maps lie exactly over the images, pixel for pixel.

`count` is the number of sections, and `vary` changes the rock a little each time. With the same `seed`, you get the same images again.

## The limits

> Not proven yet: that a program trained on these images works on real slides. Keep some real ones to check it.
