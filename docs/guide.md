# Every setting of a recipe, in images

Each row changes one setting of a small rock, with the same seed. Settings that act on the number or the kind of grains draw other
grains; the others leave them in place. Everything here is computed by Raylith.
The file [`examples/guide.yml`](../examples/guide.yml) holds the rocks of this page, and `python examples/guide.py` makes it
again. The rules of a recipe in one page: `raylith schema rock`, or the
[reference](../python/raylith/skills/raylith/references/recipe.md).

## The rock as a whole

These settings concern every grain.

### `version`

Version of the format, always 1. It can be left out.

### `name`

Name of the rock. It names the files that a simulation writes.

### `settings`

Numbers of the engine that differ for this rock, group by group: here the refractive index of the resin that holds the slide. `raylith show settings` prints the 465 of them, with what they mean.

![settings: 1.4, 1.54, 1.7](images/guide/settings.jpg)

### `minerals`

Entries of the catalogue that differ for this rock: here the fractures of garnet. `raylith show garnet` prints what can be changed.

![minerals: 0, 0.4, 1](images/guide/minerals.jpg)

## The mosaic

Grains that lock together and fill the space left by the others. Every rock has one: the quartz of a quartzite, the groundmass of a lava, the cement of a sandstone.

### `mosaic.size_um`

Usual size of its grains, in micrometres.

![mosaic.size_um: 80, 200, 500](images/guide/mosaic_size_um.jpg)

### `mosaic.size_spread`

0 makes grains of one size, 1 very uneven ones.

![mosaic.size_spread: 0, 0.3, 1](images/guide/mosaic_size_spread.jpg)

### `mosaic.suture_um`

How far the contacts wave, in micrometres: 0 for a rock at equilibrium, more for a strained one.

![mosaic.suture_um: 0, 15, 40](images/guide/mosaic_suture_um.jpg)

### `mosaic.flattening`

Width of the grains over their height.

![mosaic.flattening: 1, 2, 4](images/guide/mosaic_flattening.jpg)

### `mosaic.matrix`

`true` when the mosaic is a matrix or a cement, not grains of the rock itself. Only the measures change, never the image.

## Foliation and folds

### `foliation.tilt_deg`

Slope of the foliation in the image, in degrees. Grains follow it if their `placement.alignment` is above 0.

![foliation.tilt_deg: 0, 30, 90](images/guide/foliation_tilt_deg.jpg)

### `foliation.lineation_deg`

How far the lineation leaves the image: 0 in the image, 90 along the light. Here the c axes of quartz follow it, under the 530 nm plate: seen end on, they keep only the purple of the plate.

![foliation.lineation_deg: 0, 45, 90](images/guide/foliation_lineation_deg.jpg)

### `foliation.fold.wavelength_um`

Distance from one fold to the next, in micrometres.

![foliation.fold.wavelength_um: 400, 800, 1600](images/guide/foliation_fold_wavelength_um.jpg)

### `foliation.fold.amplitude_um`

Height of the folds, in micrometres.

![foliation.fold.amplitude_um: 0, 60, 150](images/guide/foliation_fold_amplitude_um.jpg)

### `foliation.layers.spacing_um`

Light and dark layers along the foliation, as in a gneiss: usual distance from one dark layer to the next, in micrometres. They act on the minerals whose `placement.layering` is not 0.

![foliation.layers.spacing_um: 300, 600, 1200](images/guide/foliation_layers_spacing_um.jpg)

### `foliation.layers.share`

Share of the rock that the dark layers take, 0 to 1. The amount of each mineral does not change: in thin layers, micas crowd.

![foliation.layers.share: 0.15, 0.35, 0.7](images/guide/foliation_layers_share.jpg)

## Damage

What time, stress and the workshop did to the rock.

### `damage.weathering`

Brown cracks across the grains, and specks of dust, 0 to 1.

![damage.weathering: 0, 0.5, 1](images/guide/damage_weathering.jpg)

### `damage.cracks`

Dark open cracks in bundles, as in a strained rock, 0 to 1.

![damage.cracks: 0, 0.5, 1](images/guide/damage_cracks.jpg)

### `damage.breaks`

Long and nearly straight breaks that run through several grains, 0 to 1.

![damage.breaks: 0, 0.5, 1](images/guide/damage_breaks.jpg)

### `damage.crushed_contacts`

Seams of powder and short cracks between the grains, 0 to 1.

![damage.crushed_contacts: 0, 0.5, 1](images/guide/damage_crushed_contacts.jpg)

### `damage.open_contacts_um`

Contacts that came apart and hold resin, black between crossed polars: largest width in micrometres. The resin takes its room from the grains, so the shares of the minerals drop.

![damage.open_contacts_um: 0, 30, 80](images/guide/damage_open_contacts_um.jpg)

### `damage.shear.angle_deg`

Direction of crushed bands, in degrees, counted like the angles of the image.

![damage.shear.angle_deg: 0, 45, 90](images/guide/damage_shear_angle_deg.jpg)

### `damage.shear.spacing_um`

Usual distance between two bands, in micrometres.

![damage.shear.spacing_um: 250, 500, 1000](images/guide/damage_shear_spacing_um.jpg)

### `damage.shear.crushing`

From cracked, 0, to crushed, 1: wider bands, and smaller splinters.

![damage.shear.crushing: 0.2, 0.6, 1](images/guide/damage_shear_crushing.jpg)

### `damage.patches.share`

Zones where fluids altered the rock: the share of the rock that they cover. A mineral suffers as its `alteration.clouding` says.

![damage.patches.share: 0, 0.3, 0.7](images/guide/damage_patches_share.jpg)

### `damage.patches.size_um`

Usual distance between two zones, in micrometres.

![damage.patches.size_um: 200, 500, 1200](images/guide/damage_patches_size_um.jpg)

### `damage.patches.strength`

From faint, 0, to dark, 1. Brown and green tints: `raylith show settings`, groups `patch` and `tint`.

![damage.patches.strength: 0.2, 0.6, 1](images/guide/damage_patches_strength.jpg)

### `damage.patches.along_cracks`

Water comes in by the cracks: 0 puts the zones anywhere, 1 all along `damage.cracks` and `damage.breaks`. They cover the same share of the rock.

![damage.patches.along_cracks: 0, 0.5, 1](images/guide/damage_patches_along_cracks.jpg)

## A phase: which mineral, how much, what shape

`phases` lists the minerals from the first to crystallize to the last: a phase grows over those that follow it. Below, `phases.0` is the first of the list.

### `phases.mineral`

A name of `raylith list minerals`. `pore`, `air` (a bubble) and `glass` work too.

![phases.mineral: garnet, staurolite, tourmaline](images/guide/phase_mineral.jpg)

### `phases.rock`

Instead of `mineral`: each grain is a piece of this rock, given by its name or written in place.

![phases.rock: granite, basalt, marble](images/guide/phase_rock.jpg)

### `phases.fraction`

Share of the volume of the rock, 0 to 1. One phase may say `rest`.

![phases.fraction: 0.05, 0.2, 0.5](images/guide/phase_fraction.jpg)

### `phases.habit`

`crystal` has its own faces, `anhedral` is lobed, `rounded` is worn, `angular` is broken. The default, `mosaic`, fills what the others leave.

![phases.habit: crystal, anhedral, rounded, angular](images/guide/phase_habit.jpg)

### `phases.size_um`

Longest dimension of a usual grain, in micrometres. A `mosaic` phase takes the size of the mosaic instead.

![phases.size_um: 150, 350, 800](images/guide/phase_size_um.jpg)

### `phases.shape.size_spread`

How uneven the sizes are: 0.1 for a well sorted rock, 0.6 for a badly sorted one.

![phases.shape.size_spread: 0, 0.3, 0.8](images/guide/phase_shape_size_spread.jpg)

### `phases.shape.stretch`

Stretches the crystal along a*, b and c: a needle or a plate from the same faces.

![phases.shape.stretch: [1, 1, 1], [1, 1, 3], [3, 3, 1]](images/guide/phase_shape_stretch.jpg)

### `phases.shape.roughness_um`

How far the outline leaves its ideal shape, in micrometres.

![phases.shape.roughness_um: 0, 10, 40](images/guide/phase_shape_roughness_um.jpg)

### `phases.shape.lobes`

Depth of the embayments of an `anhedral` grain, as a share of its size.

![phases.shape.lobes: 0, 0.2, 0.5](images/guide/phase_shape_lobes.jpg)

### `phases.shape.alignment`

Lays the outline of grains without faces flat in the foliation, 0 to 1. The crystal inside keeps its own direction, as in a sediment.

![phases.shape.alignment: 0, 0.6, 1](images/guide/phase_shape_alignment.jpg)

### `phases.shape.bow`

Bends a `rounded` grain along its shortest axis, as the valve of a shell: 0 is flat, 1 an arch a quarter as high as it is wide. With a flat `shape.stretch`, here `[1, 0.08, 0.8]`.

![phases.shape.bow: 0, 0.5, 1](images/guide/phase_shape_bow.jpg)

## A phase: where its grains are

### `phases.placement.alignment`

0 when grains lie at random, 1 when all lie flat in the foliation.

![phases.placement.alignment: 0, 0.7, 1](images/guide/phase_placement_alignment.jpg)

### `phases.placement.clustering`

Chance that a grain grows against another of the same kind, 0 to 1.

![phases.placement.clustering: 0, 0.6, 0.95](images/guide/phase_placement_clustering.jpg)

### `phases.placement.domain_um`

Grains closer than this share one orientation, as pieces of one large crystal: they go dark together.

![phases.placement.domain_um: none, 400, 1200](images/guide/phase_placement_domain_um.jpg)

### `phases.placement.loose`

`true` keeps grains clear of each other, as sand set in resin.

![phases.placement.loose: false, true](images/guide/phase_placement_loose.jpg)

### `phases.placement.vein`

`true` for a vein: its walls get steps, as high as `shape.roughness_um`. To cut the whole rock, the mineral must also be a thin and very long sheet: here `size_um: 12000` and `stretch: [1, 0.006, 1]`.

![phases.placement.vein: false, true](images/guide/phase_placement_vein.jpg)

### `phases.placement.branches`

Thinner veins that leave each `vein`, or each other.

![phases.placement.branches: 0, 2, 6](images/guide/phase_placement_branches.jpg)

### `phases.placement.wrapped`

`true` for hard grains in a rock that flowed: the foliation, and every other mineral, bend around them. Here garnets in a mica schist.

![phases.placement.wrapped: false, true](images/guide/phase_placement_wrapped.jpg)

### `phases.placement.layering`

Which layers of `foliation.layers` the grains prefer: 1 the dark ones only, -1 the light ones only, 0 no matter which.

![phases.placement.layering: 0, 1, -1](images/guide/phase_placement_layering.jpg)

## A phase: composition and twins

### `phases.composition.mean`

Place in a solid solution, 0 to 1. Also written `An50`, `Fo85` or `En70`. The indices follow, and with them the colours between crossed polars.

![phases.composition.mean: 0.1, 0.5, 0.9](images/guide/phase_composition_mean.jpg)

### `phases.composition.spread`

How much the composition changes from one grain to another.

![phases.composition.spread: 0, 0.1, 0.3](images/guide/phase_composition_spread.jpg)

### `phases.composition.zoning`

How much it changes from the core of a grain to its rim.

![phases.composition.zoning: 0, 0.3, 0.6](images/guide/phase_composition_zoning.jpg)

### `phases.color.variety`

Another usual colour of the mineral. Biotite is brown, `red` when it is rich in titanium, `green` when it is rich in ferric iron. Hornblende is green or `brown`; chlorite is grey or `brown` between crossed polars; serpentines are nearly colourless or `yellow`; sphalerite is yellow to brown, `pale` or `dark`; augite is greyish green, `brown`, or `green` in alkaline rocks; garnet is pink, or nearly grey (`pale`). A rock changed by `vary` can draw one.

![phases.color.variety: none, red, green](images/guide/phase_color_variety.jpg)

### `phases.color.depth`

How deep the colour is: 2 absorbs as a slide twice as thick, 0 is colourless. `vary` changes it a little in each rock.

![phases.color.depth: 0.4, 1, 2](images/guide/phase_color_depth.jpg)

### `phases.twins.width_um`

Usual width of the lamellae, in micrometres. It follows the size of the grain by default.

![phases.twins.width_um: 10, 40, 120](images/guide/phase_twins_width_um.jpg)

### `phases.twins.taper`

How much the lamellae thin out and vanish, 0 to 1. High in strained rocks.

![phases.twins.taper: 0, 0.5, 1](images/guide/phase_twins_taper.jpg)

### `phases.twins.share`

Share of the crystals that have twins, 0 to 1. By default 0.92 in plagioclase, and 0.3 for the crosses of staurolite. The slide can miss the twins of a crystal that has some.

![phases.twins.share: 0, 0.5, 1](images/guide/phase_twins_share.jpg)

### `phases.twins.cross_deg`

For staurolite, whose crystals grow through each other: keeps only the crosses at 60 degrees, or those at 90. Without it, 9 crosses out of 10 are at 60 degrees, as counted on real crystals. Here the crystals are laid so that the slide cuts the crosses flat.

![phases.twins.cross_deg: 60, 90](images/guide/phase_twins_cross_deg.jpg)

## A phase: alteration

### `phases.alteration.clouding`

Cloudy dust, 0 to 1. Unless `sericite` says otherwise, small white micas come with it.

![phases.alteration.clouding: 0, 0.5, 1](images/guide/phase_alteration_clouding.jpg)

### `phases.alteration.sericite`

Flakes of white mica in feldspar, 0 to 1.

![phases.alteration.sericite: 0, 0.5, 1](images/guide/phase_alteration_sericite.jpg)

### `phases.alteration.replaced.by`

Mineral that eats the grain, from its edges and its cracks.

![phases.alteration.replaced.by: lizardite, iddingsite, chlorite](images/guide/phase_alteration_replaced_by.jpg)

### `phases.alteration.replaced.edge_um`

Width eaten from the edges, in micrometres.

![phases.alteration.replaced.edge_um: 0, 25, 80](images/guide/phase_alteration_replaced_edge_um.jpg)

### `phases.alteration.replaced.cracks_um`

Width eaten along the fractures, in micrometres.

![phases.alteration.replaced.cracks_um: 0, 12, 40](images/guide/phase_alteration_replaced_cracks_um.jpg)

### `phases.alteration.replaced.share`

Share of the edges that are eaten, 0 to 1.

![phases.alteration.replaced.share: 0.2, 0.6, 1](images/guide/phase_alteration_replaced_share.jpg)

## A phase: inside the crystals

### `phases.inside.undulose_deg`

How far the crystal is bent, in degrees: its extinction sweeps across it as the stage turns.

![phases.inside.undulose_deg: 0, 5, 15](images/guide/phase_inside_undulose_deg.jpg)

### `phases.inside.fractures`

Fractures of the grains, 0 to 1. By default, those of the catalogue.

![phases.inside.fractures: 0, 0.5, 1](images/guide/phase_inside_fractures.jpg)

### `phases.inside.exsolution`

Share of lamellae parted from the crystal: perthite in potassic feldspar, augite in orthopyroxene.

![phases.inside.exsolution: 0, 0.2, 0.4](images/guide/phase_inside_exsolution.jpg)

### `phases.inside.myrmekite`

Worms of quartz where plagioclase meets potassic feldspar, 0 to 1.

![phases.inside.myrmekite: 0, 0.5, 1](images/guide/phase_inside_myrmekite.jpg)

### `phases.inside.pits`

Holes torn out by polishing, 0 to 1. Seen in reflected light.

![phases.inside.pits: 0, 0.5, 1](images/guide/phase_inside_pits.jpg)

### `phases.inside.cross`

Dark dust along the edges of the prism, as wide as this share of the crystal: the cross of chiastolite.

![phases.inside.cross: 0, 0.15, 0.3](images/guide/phase_inside_cross.jpg)

### `phases.inside.color_drift`

How much the colour changes little by little inside a crystal, 0 to 1. For minerals that have a colour in plain light.

![phases.inside.color_drift: 0, 0.5, 1](images/guide/phase_inside_color_drift.jpg)

### `phases.inside.aggregate_um`

Makes each grain a mass of countless crystals of this size, turned at random: chert, clay, fine serpentine. The smaller they are, the darker the grain between crossed polars, whatever the angle of the stage.

![phases.inside.aggregate_um: none, 20, 2](images/guide/phase_inside_aggregate_um.jpg)

## A phase: small crystals held inside

A crystal that grows slowly in a schist closes around the small grains that it meets. Garnet and staurolite are often full of quartz.

### `phases.inclusions.mineral`

Mineral of the small crystals held inside each grain. Each is turned its own way. Its share is taken out of the grain: the map of the minerals, and the shares measured on the section, count them apart.

![phases.inclusions.mineral: quartz, ilmenite, biotite](images/guide/phase_inclusions_mineral.jpg)

### `phases.inclusions.share`

Share of the grain that they take, 0 to 0.4.

![phases.inclusions.share: 0.05, 0.15, 0.3](images/guide/phase_inclusions_share.jpg)

### `phases.inclusions.size_um`

Longest dimension of a typical one, in micrometres. The sizes vary around it.

![phases.inclusions.size_um: 30, 60, 120](images/guide/phase_inclusions_size_um.jpg)

### `phases.inclusions.core`

Part of the grain that holds them, from its centre: 1 for the whole grain, less for a riddled core with a clear rim, as in many garnets. The slide misses the core of some grains.

![phases.inclusions.core: 1, 0.7, 0.4](images/guide/phase_inclusions_core.jpg)

### `phases.inclusions.aligned`

How much they lie in the foliation, as the rock had it while the grain closed around them: 0 for any direction, 1 for all alike.

![phases.inclusions.aligned: 0, 0.5, 1](images/guide/phase_inclusions_aligned.jpg)

## A phase: coated grains and shells

For `rounded` grains made of tiny crystals: `inside.aggregate_um` gives their size. A whole rock of each kind: [`limestone.yml`](../examples/twenty_rocks/limestone.yml) and [`oolitic_limestone.yml`](../examples/oolitic_limestone.yml).

### `phases.inside.fibres`

Sets the tiny crystals in order: `across` the layers of the grain, as in many ooids and in the walls of foraminifera, or `along` them, as in many shells. In a round grain, `across` draws a dark cross whose arms stay along the polarizers as the stage turns; with `along`, it depends on how the slide cuts the grain.

![phases.inside.fibres: none, across, along](images/guide/phase_inside_fibres.jpg)

### `phases.inside.growth_um`

Thickness of the growth layers, in micrometres. Some are darker than others.

![phases.inside.growth_um: none, 15, 40](images/guide/phase_inside_growth_um.jpg)

### `phases.inside.core`

Width of a core without order, dark as mud, over that of the grain, 0 to 1. The slide misses the core of many grains.

![phases.inside.core: 0, 0.3, 0.6](images/guide/phase_inside_core.jpg)

### `phases.inside.chambers.wall_um`

Chambers that the animal left in its shell: thickness of the walls, in micrometres.

![phases.inside.chambers.wall_um: 10, 24, 45](images/guide/phase_inside_chambers_wall_um.jpg)

### `phases.inside.chambers.turns`

Turns of the spiral that the chambers follow. 0 leaves one hollow inside a single wall, as in an ostracod.

![phases.inside.chambers.turns: 0, 2, 5](images/guide/phase_inside_chambers_turns.jpg)

### `phases.inside.chambers.per_turn`

Chambers in the last turn; there are fewer in the inner ones. 0 leaves a spiral without partitions.

![phases.inside.chambers.per_turn: 0, 12, 30](images/guide/phase_inside_chambers_per_turn.jpg)

### `phases.inside.chambers.cement_um`

Size of the crystals that fill the chambers, in micrometres. Without it, they hold mud.

![phases.inside.chambers.cement_um: none, 30, 120](images/guide/phase_inside_chambers_cement_um.jpg)

## Crystals that line up

`lattice` lists families of crystals turned alike. The images are between crossed polars with the 530 nm plate, which gives one colour to each direction: a rock without fabric shows all of them.

### `phases.lattice`

Families written one by one, or the name of a published fabric (`raylith list fabrics`).

![phases.lattice: [], quartz_basal, quartz_prism](images/guide/phase_lattice.jpg)

### `phases.lattice.axis`

Axis of the crystal that is laid: `a`, `a*`, `b`, `c`, `c*`, `[x, y, z]`, or one of the forms given in the description of a recipe.

![phases.lattice.axis: c, a, [1, 0, 1]](images/guide/phase_lattice_axis.jpg)

### `phases.lattice.along`

Where it goes: `lineation`, `pole` across the foliation, `side` in the foliation and across the lineation, or `[x, y, z]`.

![phases.lattice.along: lineation, pole, side](images/guide/phase_lattice_along.jpg)

### `phases.lattice.angle_deg`

Angle between the axis and that direction, in degrees: 90 spreads the axes in a plane (girdle).

![phases.lattice.angle_deg: 0, 45, 90](images/guide/phase_lattice_angle_deg.jpg)

### `phases.lattice.spread_deg`

Scatter around that direction, in degrees.

![phases.lattice.spread_deg: 3, 15, 40](images/guide/phase_lattice_spread_deg.jpg)

### `phases.lattice.share`

Share of the crystals in the family. The others are turned at random.

![phases.lattice.share: 0.2, 0.6, 1](images/guide/phase_lattice_share.jpg)

### `phases.lattice.then.axis`

A second axis, so that the crystal no longer spins freely about the first one.

![phases.lattice.then.axis: a, b](images/guide/phase_lattice_then_axis.jpg)

### `phases.lattice.then.along`

Where that second axis goes, as close as the first one allows.

![phases.lattice.then.along: pole, side](images/guide/phase_lattice_then_along.jpg)

### `phases.lattice.euler_deg`

Angles measured by EBSD, one drawn for each crystal. `raylith ebsd measured.ctf Quartz` writes them from a file.

![phases.lattice.euler_deg: [[0, 90, 0]], [[90, 90, 0]]](images/guide/phase_lattice_euler_deg.jpg)

### `phases.lattice.quaternions`

The same orientations as above, written as quaternions `[w, x, y, z]` instead of three angles. They turn the crystal onto the slide, as in MTEX; if your program does the opposite, change the sign of x, y and z. Here y is down, as in the image: `raylith.flip_y` converts those of MTEX, where it is up.

![phases.lattice.quaternions: [[0.707, 0.707, 0, 0]], [[0.5, 0.5, 0.5, 0.5]]](images/guide/phase_lattice_quaternions.jpg)

## The slide and the microscope

Not in the recipe: arguments of `Rock.cut` (`cut`) and `Section.image` (`view`), which `raylith render` and simulations take too.

### `cut.thickness_um`

Thickness of the slide, in micrometres. 30 is the rule: quartz is then grey to white.

![cut.thickness_um: 15, 30, 60](images/guide/cut_thickness_um.jpg)

### `cut.seed`

Draw of the grains. The same seed always gives the same image.

![cut.seed: 1, 2, 3](images/guide/cut_seed.jpg)

### `view.mode`

Plane-polarized light, crossed polars, or reflected light.

![view.mode: ppl, xpl, rl](images/guide/view_mode.jpg)

### `view.stage_deg`

Angle of the stage, in degrees.

![view.stage_deg: 0, 30, 60](images/guide/view_stage_deg.jpg)

### `view.plate_nm`

Retardation of an added plate, in nanometres. `[0, 1600]` is a quartz wedge.

![view.plate_nm: 0, 147, 530](images/guide/view_plate_nm.jpg)

### `view.defocus_um`

Distance from the best focus, in micrometres. The bright Becke line goes to one side of an edge, then to the other. The usual value is 5.5.

![view.defocus_um: -15, 0, 15](images/guide/view_defocus_um.jpg)
