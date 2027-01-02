# A rock recipe, field by field

YAML or JSON. Only `name`, `mosaic` and `phases` are needed. Lengths are in micrometres, angles in degrees, shares from 0
to 1. `raylith schema rock` prints the same as a JSON Schema; `raylith show granite` gives a complete example.

```yaml
name: my_rock
mosaic: { size_um: 300, suture_um: 20 }
phases:                      # from the first to crystallize to the last
  - { mineral: garnet, fraction: 0.1, habit: crystal, size_um: 800 }
  - { mineral: quartz, fraction: rest }
```

## The whole rock

| Field | Meaning |
|---|---|
| `version` | 1 |
| `name` | used for the files |
| `mosaic` | interlocking grains that fill the space left by the others: `size_um`; `size_spread` 0 even to 1 very uneven (0.3); `suture_um` waviness of the contacts; `flattening` width over height (1); `matrix: true` if it is a matrix or a cement, for the measures only |
| `foliation` | `tilt_deg` slope in the image; `lineation_deg` 0 in the image, 90 along the light; `fold: { wavelength_um, amplitude_um }`; `layers: { spacing_um, share }` light and dark layers, as in a gneiss: the distance from one dark layer to the next, and the share of the rock that they take. Each phase says where it goes with `placement: { layering }` |
| `damage` | each from 0 to 1: `weathering` brown stains and dust; `cracks` dark open cracks; `breaks` long straight breaks through several grains; `crushed_contacts` seams of powder between grains; `open_contacts_um` contacts that came apart and hold resin, largest width in micrometres (0; it takes its room from the grains, so the shares of the minerals drop); `shear: { angle_deg, spacing_um, crushing }` crushed bands; `patches: { size_um, share, strength, along_cracks }` zones with brown and green products, in the minerals whose `clouding` is above 0; `along_cracks` 0 to 1 draws them along the `cracks` and `breaks` of the rock |
| `phases` | list, see below |
| `settings` | settings of the engine that differ: `raylith show settings` |
| `minerals` | entries of the catalogue to change or add: `raylith show biotite`. The entry `usual` is what minerals are when they do not say |

## A phase

| Field | Meaning |
|---|---|
| `mineral` | a name of `raylith list minerals`, or `pore`, `air` (bubble), `glass` |
| `rock` | instead of `mineral`: each grain is a piece of this rock, by name or written in place |
| `fraction` | share of the volume; one phase may say `rest`. An image that holds a few large crystals can have more or less: the share is right on average, over several `seed` |
| `habit` | `mosaic` fills what is left (default), `crystal` its own faces, `anhedral` lobed, `rounded` worn, `angular` broken |
| `size_um` | longest dimension of a usual grain. Ignored for `mosaic`, whose size is that of the mosaic |
| `shape` | `size_spread` of the logarithm of the size (0.3; 0.1 well sorted, 0.6 badly); `stretch: [1, 1, 1]` along a*, b, c; `roughness_um`; `lobes` depth of the embayments of `anhedral`, over the size; `alignment` 0 to 1 lays the outline flat in the foliation whatever the crystal inside (`rounded`, `angular`, `anhedral`); `bow` 0 to 1 bends a flat `rounded` grain as the valve of a shell |
| `composition` | `An25`, `Fo85`, `En70`, 0.25, or `{ mean, spread, zoning }`: from grain to grain, from core to rim. Only for solid solutions |
| `color` | `variety`, another usual colour of the mineral: biotite `red`, `green`; hornblende `brown`; chlorite `brown` (between crossed polars); lizardite, antigorite `yellow`; sphalerite `pale`, `dark`; augite `brown`, `green`; garnet `pale`. `depth` 1 by default, 2 as deep as a slide twice as thick. `vary` draws both |
| `twins` | `width_um` of the lamellae; `taper` 0 to 1, high in deformed rocks; `share` of the crystals that are twinned, 0 to 1. Staurolite grows in crosses: `twins: { share: 1, cross_deg: 60 }`, or 90 (`crystal` and `anhedral` only; 3 crystals in 10 by default). At 60, one cross in 20 holds a third crystal: `settings: { twin: { third_chance: 1 } }` for all |
| `alteration` | `clouding` 0 to 1; `sericite` white mica in feldspar, 0 to 1; `replaced: { by, edge_um, cracks_um, share }` another mineral eats it, over `edge_um` from its edges and `cracks_um` from its cracks, on that `share` of the edges (0 to 1) |
| `inside` | `undulose_deg` strain; `fractures`; `exsolution` lamellae (perthite); `myrmekite`; `pits` left by polishing, in reflected light; `cross` 0 to 1, width of the dark cross of chiastolite (andalusite, 0.15); `aggregate_um` size of the crystals when each grain is a mass of countless tiny ones: 1 for clay, 5 for chert (no orientation in the maps then); `color_drift` 0 to 1, colour that changes little by little inside a crystal, for coloured minerals. Coated grains and shells, below: `fibres`, `growth_um`, `core`, `chambers: { wall_um, turns, per_turn, cement_um }` |
| `inclusions` | small crystals held inside the grains, as the quartz of garnet and staurolite: `mineral`, `share` (0 to 0.4), `size_um`, `core` (1 everywhere, 0.6 for a riddled core with a clear rim), `aligned` (0.7: how much they lie in the foliation) |
| `placement` | `alignment` 1 when grains lie flat in the foliation; `clustering`; `domain_um` neighbours that share one orientation (pieces of one large crystal); `loose: true` grains that do not touch, as sand in resin; `vein: true` gives a vein its stepped walls. The grain must also be a thin and long sheet: `size_um: 12000`, `shape: { stretch: [1, 0.006, 1], roughness_um: 100 }`; `branches: 4` thinner veins leave each `vein`; `wrapped: true` hard grains (feldspar, garnet) around which the foliation and all the other phases bend, in a mylonite or a schist; `layering` from -1, light layers only, to 1, dark ones only (0; needs `foliation: { layers }`) |
| `lattice` | families of crystals turned alike, see below |

Crystals of the catalogue have their own proportions; `stretch` changes them. Biotite and muscovite are sheets already.

A strongly altered granite, for instance: `damage: { weathering: 1 }`, feldspars with `alteration: { clouding: 1, sericite: 0.6 }`,
and biotite of 500 um mostly eaten by chlorite:

```yaml
- mineral: biotite
  fraction: 0.1
  habit: crystal
  size_um: 500
  alteration: { clouding: 0.4, replaced: { by: chlorite, edge_um: 120, cracks_um: 40, share: 1 } }
```

Olivine of a lava, reddened: `alteration: { replaced: { by: iddingsite, edge_um: 45, cracks_um: 12 } }`. In a mantle rock, take
`lizardite` (serpentine) instead.

A gneiss: `foliation: { layers: { spacing_um: 1100, share: 0.33 } }`, biotite with `placement: { alignment: 0.9, layering: 0.9 }` and
feldspar with `placement: { layering: -0.9 }`.

A limestone with ooids or fossils: `rounded` grains with `inside: { aggregate_um }`, the size of the tiny crystals that build them.
Settings that smooth their outlines: `settings: { shape: { bump: 0.03 } }`.

```yaml
# Ooid: fibres across its layers, a dark core over 0.3 of its width
- { mineral: calcite, fraction: 0.6, habit: rounded, size_um: 650, placement: { loose: true },
    inside: { aggregate_um: 2, fibres: across, growth_um: 22, core: 0.3 } }
# Nummulite: 5 turns, 28 chambers in the last one, filled with crystals of 120 um (with mud, without cement_um)
- { mineral: calcite, fraction: 0.26, habit: rounded, size_um: 2000, shape: { stretch: [1, 0.42, 1] }, placement: { loose: true },
    inside: { aggregate_um: 8, fibres: across, chambers: { wall_um: 34, turns: 5, per_turn: 28, cement_um: 120 } } }
# Shell: a thin and bent plate, fibres along its layers
- { mineral: calcite, fraction: 0.09, habit: rounded, size_um: 1500, shape: { stretch: [1, 0.06, 0.8], bow: 0.7 }, placement: { loose: true },
    inside: { aggregate_um: 12, fibres: along, growth_um: 14 } }
```

What fills the chambers belongs to the fossil in every map: same grain, same mineral.

A sandstone with 20 % of pores: grains `rounded`, then `{ mineral: pore, fraction: 0.2 }` and the cement
`{ mineral: calcite, fraction: rest }`: both fill the space between the grains.

## Crystals that line up

```yaml
lattice:
  - { axis: c, along: side, spread_deg: 20, share: 0.55 }                      # point maximum
  - { axis: c, along: lineation, angle_deg: 90, share: 0.2 }                   # girdle
  - { axis: a, along: lineation, share: 0.1, then: { axis: b, along: pole } }              # the whole crystal is set
  - { euler_deg: [[40, 60, 25], [100, 20, 0]], spread_deg: 5, share: 0.1 }            # measured by EBSD
```

- `quaternions: [[w, x, y, z]]` instead of `euler_deg`, crystal to slide as in MTEX, but with y down: pass those of MTEX through `raylith.flip_y` first.
- Published fabrics have a name: `lattice: olivine_a`. `raylith list fabrics`, then `raylith show olivine_a`.
- `raylith ebsd measured.ctf Quartz` writes the `euler_deg` family from a real EBSD file.
- `axis`: `a`, `a*`, `b`, `c`, `c*`, `[x, y, z]`, or `{ from_c_to_a_deg: 30 }`, `{ from_c_to_b_deg: 30 }`,
  `{ from_a_to_b_deg: 30 }`, `{ plane: [1, 0, 1] }` (its pole), `{ row: [1, 0, 0] }`.
- `along`: `lineation`, `pole` (across the foliation), `side` (in the foliation, across the lineation), or `[x, y, z]`.
- `spread_deg`: scatter (15). Crystals that no `share` takes are turned at random, or by `alignment`.
