# Pores

Water and oil move through the holes of a rock. Raylith finds these holes, measures them, and tells whether they join.

```{picture} pores
A sandstone in plain light. The pores are painted blue, as with the resin used in laboratories.
```

## Do it yourself

If Raylith is not installed yet:

```sh
pip install raylith
```

Run this example.

```{run}
import raylith

section = raylith.Rock("sandstone").cut(1000, 750, pixel_um=4, seed=2)
result = raylith.measure.pores(section, depth_um=1500)

print(f"pores in the image:           {result['share']:.1%}")
print(f"largest group, on the slide: {result['largest']:.0%}")
print(f"largest group, in the rock:  {result['volume']['largest']:.0%}")
```

## How to read it

The pores fill {value}`result['share'] :.1%` of the image. On the slide, they look apart: the largest group holds only {value}`result['largest'] :.0%` of them.

In the rock, they also meet above and below the slide. There, the largest group holds {value}`result['volume']['largest'] :.0%` of them. That is what a slide alone cannot show.

## The limits

> Raylith tells whether the holes join. It does not compute how fast water flows through them.
