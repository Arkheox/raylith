"""Match a simulated section to a photograph, and measure how close they are."""
import numpy as np

from ._raylith import Camera, RaylithError

#: Contrasts that `fit_camera` tries.
CONTRASTS = tuple(np.arange(0.7, 2.21, 0.1).tolist())


def _linear(srgb):
    v = np.asarray(srgb, float) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def _encode(v):
    v = np.clip(v, 0, 1)
    return 255 * np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def _tone(v, knee):
    soft = knee + (1 - knee) * (1 - np.exp(-np.maximum(v - knee, 0) / (1 - knee)))
    return np.where(v < knee, v, soft)


def _steps(trim):
    if not 0 <= trim < 0.5:
        raise RaylithError(f"trim must be from 0 to less than 0.5, got {trim}")
    return np.linspace(trim, 1 - trim, 101)


def _quantiles(image, trim):
    pixels = np.asarray(image).reshape(-1, 3)
    return np.quantile(pixels, _steps(trim), axis=0)


def softness(image, *, near_px=1, far_px=4, quantile=0.995):
    """Width of the sharpest edges: contrast `far_px` pixels apart over contrast `near_px` apart. Both are taken
    at a high `quantile`, on the strongest edges only, so that calm areas do not count."""
    grey = _grey(image)

    def strongest(n):
        across, down = np.abs(grey[:, n:] - grey[:, :-n]), np.abs(grey[n:] - grey[:-n])
        return np.quantile(np.concatenate([across.ravel(), down.ravel()]), quantile)

    return float(strongest(far_px) / max(strongest(near_px), 1e-6))


def _speckle(image):
    """Noise of an image, out of 255: how much each pixel leaves its neighbours in the quietest tenth of the image.
    A plain slope gives none (Immerkaer, 1996)."""
    grey = _grey(image)
    rough = np.abs(sum(weight * grey[y:y + grey.shape[0] - 2, x:x + grey.shape[1] - 2]
                       for y, row in enumerate(((1, -2, 1), (-2, 4, -2), (1, -2, 1))) for x, weight in enumerate(row)))
    side = 8
    height, width = (n // side for n in rough.shape)
    blocks = rough[:height * side, :width * side].reshape(height, side, width, side).mean((1, 3))
    # Mean distance of a Gaussian to its middle, times the length of the weights.
    return float(np.quantile(blocks, 0.1) * (np.pi / 2) ** 0.5 / 6)


def _fit_noise(section, photo, mode, stage_deg, fitted):
    """Noise of the sensor that gives the picture the speckle of the photograph."""
    target = _speckle(photo) ** 2

    def seen(noise):
        camera = fitted["camera"].replace(noise=noise)
        return _speckle(section.image(mode, stage_deg, exposure=fitted["exposure"], camera=camera)) ** 2

    # Squares of independent speckles add up: a straight line gives the noise, once more to be closer.
    still, noise = seen(0), 0.02
    if target <= still:
        return 0.0
    for _ in range(3):
        noise = min(noise * ((target - still) / max(seen(noise) - still, 1e-9)) ** 0.5, 0.5)
    return noise


def _spread(image, near_px=1, far_px=4):
    """How spread out the edges are, whatever the noise: contrast `far_px` apart over contrast `near_px` apart, each from the
    product of two neighbouring lines, where the noise of one ignores that of the other."""
    grey = _grey(image)

    def shared(n):
        across, down = grey[:, n:] - grey[:, :-n], grey[n:] - grey[:-n]
        return (across[1:] * across[:-1]).mean() + (down[:, 1:] * down[:, :-1]).mean()

    return float((max(shared(far_px), 0) / max(shared(near_px), 1e-9)) ** 0.5)


def _fit_blur(section, photo, mode, stage_deg, fitted, most_px):
    """Blur of the objective that spreads the edges of the picture as those of the photograph."""
    target = _spread(photo)
    low, high = 0.0, most_px * section.pixel_um
    for _ in range(7):
        middle = 0.5 * (low + high)
        image = section.image(mode, stage_deg, exposure=fitted["exposure"],
                              camera=fitted["camera"].replace(blur_um=middle, noise=0))
        low, high = (middle, high) if _spread(image) < target else (low, middle)
    return 0.5 * (low + high)


def _fit_tones(section, photo, mode, stage_deg, usual, contrasts, trim):
    """Exposure, tint and contrast that give the picture the tones of the photograph."""
    target = _quantiles(photo, trim)
    knee = section.rock.settings["sensor"]["knee"]
    # Dim enough to stay on the straight part of the tone curve.
    dim = 0.3
    plain = section.image(
        mode,
        stage_deg,
        exposure=dim,
        camera=usual.replace(noise=0, tint=(1, 1, 1)),
    )
    tones = _quantiles(_linear(plain) / dim, trim)
    best = None
    for contrast in contrasts:
        low, high = np.full(3, 1e-3), np.full(3, 30.0)
        # Error of the mean tone grows with the gain: bisection, one gain per channel.
        for _ in range(40):
            gain = np.sqrt(low * high)
            bright = _encode(_tone((tones * gain) ** contrast, knee)).mean(0) > target.mean(0)
            high, low = np.where(bright, gain, high), np.where(bright, low, gain)
        error = np.abs(_encode(_tone((tones * gain) ** contrast, knee)) - target).mean()
        if best is None or error < best[0]:
            best = error, contrast, gain
    _, contrast, gain = best
    exposure = float(gain.max())
    return {
        "exposure": exposure,
        "camera": usual.replace(tint=[float(g / exposure) for g in gain], contrast=float(contrast)),
    }


def fit_camera(section, photo, mode="ppl", stage_deg=0.0, *, contrasts=CONTRASTS, first_blur_um=0.7,
               most_blur_px=0.9, trim=0.005, vignetting=None):
    """Exposure and camera (tint, contrast, blur, noise) that bring `section.image(mode)` closest to the photograph.

    Compares the distributions of tones, not pixels: the two sections hold different grains.
    Returns the keyword arguments `exposure` and `camera` of `section.image`.

    `contrasts` are the ones tried. The search for the blur starts from `first_blur_um` and stops at `most_blur_px`: a
    photograph blurrier than that gets this value. `trim`: share of the darkest and of the brightest pixels left out.
    `vignetting`: how dark the corners of the photograph are, that of `Camera` by default; 0 when it was cropped to its middle.
    """
    if not len(contrasts):
        raise RaylithError("contrasts must hold at least one value")
    photo = np.asarray(photo)
    usual = Camera(blur_um=first_blur_um) if vignetting is None else Camera(blur_um=first_blur_um, vignetting=vignetting)
    fitted = _fit_tones(section, photo, mode, stage_deg, usual, contrasts, trim)
    # Noise passes for sharp edges, and blur mixes light and dark: each is fitted with what is known of the others.
    for _ in range(2):
        noise = _fit_noise(section, photo, mode, stage_deg, fitted)
        fitted["camera"] = fitted["camera"].replace(noise=noise)
        blur_um = _fit_blur(section, photo, mode, stage_deg, fitted, most_blur_px)
        fitted = _fit_tones(section, photo, mode, stage_deg, usual.replace(blur_um=blur_um, noise=noise), contrasts, trim)
    return fitted


def _coarse(image, step):
    """The image with squares of `step` pixels merged, as light adds up."""
    height, width = (n // step * step for n in image.shape[:2])
    parts = _linear(image[:height, :width]).reshape(height // step, step, width // step, step, 3)
    return _encode(parts.mean((1, 3)))


def _gains(tones, target, contrast, knee, tint=None):
    """Gain of each channel, or one gain for all with a `tint`, that gives the mean tones of the target."""
    low, high = np.full(3, 1e-3), np.full(3, 30.0)
    for _ in range(35):
        gain = np.sqrt(low * high)
        above = _encode(_tone((tones * gain * (1 if tint is None else tint)) ** contrast, knee)).mean(0) - target.mean(0)
        bright = above > 0 if tint is None else np.full(3, above.mean() > 0)
        high, low = np.where(bright, gain, high), np.where(bright, low, gain)
    return gain * (1 if tint is None else tint)


def _tone_gap(pixels, photos, contrasts, knee, trim=0.005):
    """Gap between the colours of the first view and its photograph, once the camera is fitted: its contrast and its gains.
    With two views, both have the same contrast and the same tint, that of the second one, in plain light."""
    tones, target = ([np.quantile(v, _steps(trim), axis=0) for v in views] for views in (pixels, photos))
    best, left, step = None, list(contrasts), max(np.diff(sorted(contrasts)), default=0) / 2
    while left:
        contrast = left.pop(0)
        gains, tint = [], None
        for ours, real in zip(tones[::-1], target[::-1]):
            gains.insert(0, _gains(ours, real, contrast, knee, tint))
            tint = gains[0] / gains[0].max()
        error = sum(np.abs(_encode(_tone((v * g) ** contrast, knee)) - r).mean() for v, g, r in zip(tones, gains, target))
        if best is None or error < best[0]:
            best = error, contrast, gains[0]
        if not left and step > 0.02:
            # Closer and closer to the best one.
            left, step = [best[1] - step, best[1] + step], step / 2
    _, contrast, gain = best
    # A few thousand pixels, spread evenly, tell the same.
    ours, real = (v[:: max(1, len(v) // 20_000)] for v in (pixels[0], photos[0]))
    return _color_gap(_encode(_tone((ours * gain) ** contrast, knee)), real, 32, trim)


def _lowest(places, gaps):
    """Where a curve is the lowest, between its points: a parabola through the five around the lowest one."""
    k = int(np.argmin(gaps))
    near = slice(max(0, min(k - 2, len(gaps) - 5)), max(0, min(k - 2, len(gaps) - 5)) + 5)
    a, b, _ = np.polyfit(places[near], gaps[near], 2)
    if a <= 0:
        return float(places[k])
    return float(np.clip(-b / (2 * a), places[max(k - 1, 0)], places[min(k + 1, len(places) - 1)]))


def fit_thickness(rock, crossed, plain=None, *, pixel_um, thicknesses_um=(18, 23, 28, 33, 38, 43, 48), draws=4, side_px=200,
                  stage_deg=0.0, contrasts=CONTRASTS[::2], close=0.1, seed=0, vignetting=0.0):
    """Thickness of a real slide, from its photograph between crossed polars: the one whose colours are the closest.

    `rock` is the recipe that looks like it; `pixel_um`, the size of a pixel of the photograph. `plain`: photograph of the same
    place in plane-polarized light, by the same camera with the same white balance. It gives the tint and the contrast of the
    camera, which otherwise can be mistaken for a thickness: pass it whenever you have it.

    Each of the `thicknesses_um` is simulated `draws` times, then others around the best, on a field as large as the photograph,
    `side_px` pixels wide. `vignetting`: how dark the corners of the photographs are, as in `Camera`; most
    microscopes correct them, hence 0. Crop masked corners away.
    Returns:
    `thickness_um`; `error_um`, how far the same search falls when a section simulated at that thickness takes the place of
    the photograph, that is with a perfect recipe; `range_um`, the thinnest and the thickest that do almost as well, within a
    share `close` of the best, and at least that error; `gaps`, distance between colours for each thickness tried, out of 255; `expected_gap`, what it is for a simulated section.

    Do not trust the thickness when `range_um` is wide, when it touches the first or the last value tried, or when the best
    gap is far above the expected one: the photograph holds too few grains, or the recipe is not that of the rock. A hundred
    grains or more are needed.
    """
    places = np.array(sorted(thicknesses_um), float)
    if len(places) < 5 or len(np.unique(places)) < len(places) or places[0] <= 0:
        raise RaylithError("thicknesses_um must hold at least five different values above zero")
    if draws < 2:
        raise RaylithError(f"draws must be at least 2, got {draws}")
    if not len(contrasts):
        raise RaylithError("contrasts must hold at least one value")
    views = [np.asarray(v) for v in (crossed, plain) if v is not None]
    if any(v.ndim != 3 or v.shape[2] != 3 or v.dtype != np.uint8 for v in views):
        raise RaylithError("photographs must be arrays of 8-bit colours, (height, width, 3)")
    step = max(1, round(min(views[0].shape[:2]) / side_px))
    if min(v.shape[0] for v in views) < 50 * step or min(v.shape[1] for v in views) < 50 * step:
        raise RaylithError("the photographs are too small: at least 50 pixels are needed")
    real = [_coarse(v, step) for v in views]
    height, width = real[0].shape[:2]
    real = [v.reshape(-1, 3) for v in real]
    knee = rock.settings["sensor"]["knee"]
    # A dim image stays on the straight part of the tone curve.
    dim, camera = 0.3, Camera(noise=0, vignetting=vignetting, tint=(1, 1, 1))
    modes = ("xpl", "ppl")[: len(views)]

    def simulate(thickness, draw):
        section = rock.cut(width, height, pixel_um=pixel_um * step, seed=seed + draw, thickness_um=thickness, supersample=2)
        return [_linear(section.image(m, stage_deg, exposure=dim, camera=camera)).reshape(-1, 3) / dim for m in modes]

    made = {float(place): [simulate(float(place), k) for k in range(draws)] for place in places}

    def gaps(target, left_out=None, among=None):
        out = []
        for place in made if among is None else among:
            kept = [c for k, c in enumerate(made[place]) if k != left_out]
            out.append(_tone_gap([np.concatenate([c[k] for c in kept]) for k in range(len(modes))], target, contrasts, knee))
        return np.array(out)

    found = dict(zip(places.tolist(), gaps(real)))
    # Then closer ones, around the first answer.
    first = _lowest(places, np.array(list(found.values())))
    closer = [v for v in (round(first + away, 2) for away in (-4, -2, 0, 2, 4)) if v > 0 and v not in made]
    for place in closer:
        made[place] = [simulate(place, k) for k in range(draws)]
    found.update(zip(closer, gaps(real, among=closer)))
    found = dict(sorted(found.items()))
    places = np.array(list(found))
    made = {float(place): made[float(place)] for place in places}
    thickness = _lowest(places, np.array(list(found.values())))
    # The same search, on slides whose thickness is known: the closest ones that were simulated.
    again, expected = [], []
    for known in places[np.argsort(np.abs(places - thickness))[:3]].tolist():
        for draw, cut in enumerate(made[known]):
            exposed = [_encode(_tone(v / np.quantile(v, 0.99), knee)) for v in cut]
            curve = gaps(exposed, draw)
            again.append(_lowest(places, curve) - known)
            expected.append(curve.min())
    good = [place for place, gap in found.items() if gap <= (1 + close) * min(found.values())]
    error = float(np.sqrt(np.mean(np.square(again))))
    return {
        "thickness_um": thickness,
        "error_um": error,
        "range_um": (min(*good, thickness - error), max(*good, thickness + error)),
        "expected_gap": float(np.mean(expected)),
        "gaps": {place: float(gap) for place, gap in found.items()},
    }


def _grey(image):
    return np.asarray(image, float) @ [0.2126, 0.7152, 0.0722]


def edge_density(image, threshold=18):
    """Share of the pixels that lie on a visible edge: brightness changes by more than `threshold`, out of 255."""
    down, across = np.gradient(_grey(image))
    return float((np.hypot(down, across) > threshold).mean())


def grain_scale(image, level=0.3):
    """Distance in pixels at which brightness stops resembling itself: its autocorrelation falls to `level`."""
    grey = _grey(image)
    grey = grey - grey.mean()
    power = np.abs(np.fft.fft2(grey, [2 * n for n in grey.shape])) ** 2
    correlation = np.fft.ifft2(power).real
    overlap = [np.arange(n, 0, -1) / n for n in grey.shape]
    curve = 0.5 * (
        correlation[0, : grey.shape[1] // 2] / overlap[1][: grey.shape[1] // 2]
        + np.interp(
            np.arange(grey.shape[1] // 2),
            np.arange(grey.shape[0] // 2),
            correlation[: grey.shape[0] // 2, 0] / overlap[0][: grey.shape[0] // 2],
        )
    )
    below = np.flatnonzero(curve < level * curve[0])
    return float(below[0]) if len(below) else float(len(curve))


def _spectrum(image, rings, scales_px):
    """Share of the variations of brightness at each scale."""
    grey = _grey(image)
    window = np.outer(*(np.hanning(n) for n in grey.shape))
    grey = (grey - (grey * window).sum() / window.sum()) * window
    power = np.abs(np.fft.fft2(grey)) ** 2
    cycles = np.hypot(np.fft.fftfreq(grey.shape[0])[:, None], np.fft.fftfreq(grey.shape[1]))
    edges = np.geomspace(1 / max(scales_px), 1 / min(scales_px), rings + 1)
    ring = np.digitize(cycles.ravel(), edges)
    total = np.bincount(ring, power.ravel(), rings + 2)[1:-1]
    count = np.bincount(ring, minlength=rings + 2)[1:-1]
    with np.errstate(invalid="ignore"):
        density = total / count
    return density / max(total.sum(), 1e-12)


def _color_gap(a, b, directions, trim):
    """Sliced Wasserstein distance: colours are compared along many directions of the colour space,
    so that a red and a green swapped are seen, which `tones` misses."""
    axes = np.random.default_rng(0).normal(size=(directions, 3))
    axes /= np.linalg.norm(axes, axis=1, keepdims=True)
    steps = _steps(trim)
    a, b = (np.quantile(np.asarray(v, float).reshape(-1, 3) @ axes.T, steps, axis=0) for v in (a, b))
    return np.abs(a - b).mean()


def compare(image, photo, *, trim=0.005, edge_threshold=18, grain_level=0.3, scales_px=(50, 2), rings=32,
            directions=64):
    """How far a simulated image is from a photograph taken at the same scale.

    `tones`: mean gap between the two distributions of tones, channel by channel, out of 255 (Wasserstein).
    `light`: the same for the luminance. `colors`: the same for whole colours, channels together.
    `edges` and `grains`: edge density and grain scale, simulated over real. 1 is a perfect match.
    `spectrum`: mean gap between the two Fourier spectra, in decibels. 0 is a perfect match. The two halves of one photograph of `references/` are 0.4 to 1.1 apart, two different
    rocks 0.6 to 4.8.

    These numbers depend on the options: keep the same ones to compare results. `trim`: share of the darkest and of
    the brightest pixels left out. `edge_threshold`: see `edge_density`. `grain_level`: see `grain_scale`.
    `scales_px`: largest and smallest scale of the spectra, cut in `rings` steps. `directions`: number of directions
    of the colour space for `colors`.
    """
    steps = _steps(trim)
    light = [np.quantile(_grey(v), steps) for v in (image, photo)]
    ours, real = (_spectrum(v, rings, scales_px) for v in (image, photo))
    seen = (ours > 0) & (real > 0)  # small images have empty rings
    gap = 10 * np.abs(np.log10(ours[seen] / real[seen]))
    return {
        "tones": float(np.abs(_quantiles(image, trim) - _quantiles(photo, trim)).mean()),
        "light": float(np.abs(light[0] - light[1]).mean()),
        "colors": float(_color_gap(image, photo, directions, trim)),
        "edges": edge_density(image, edge_threshold) / max(edge_density(photo, edge_threshold), 1e-6),
        "grains": grain_scale(image, grain_level) / grain_scale(photo, grain_level),
        "spectrum": float(gap.mean()) if seen.any() else 0.0,
    }


def frechet_distance(simulated, real):
    """Frechet distance between two sets of features, (images, features): FID when they come from
    Inception. Raylith ships no network: pass the features of the one you trust.

    Biased upwards for small sets: use the same number of images, thousands of them, or else
    `kernel_distance`.
    """
    a, b = (np.asarray(v, float) for v in (simulated, real))
    ca, cb = (np.atleast_2d(np.cov(v, rowvar=False)) for v in (a, b))
    values, axes = np.linalg.eigh(ca)
    root = (axes * np.sqrt(np.maximum(values, 0))) @ axes.T
    shared = np.sqrt(np.maximum(np.linalg.eigvalsh(root @ cb @ root), 0)).sum()
    return float(((a.mean(0) - b.mean(0)) ** 2).sum() + np.trace(ca) + np.trace(cb) - 2 * shared)


def kernel_distance(simulated, real, *, degree=3, offset=1.0):
    """Kernel distance between two sets of features, (images, features): KID when they come from
    Inception. Unbiased, so that small sets can be used; it can fall slightly below 0.
    The kernel is `(a . b / size + offset) ^ degree`; the usual one has a degree of 3 and an offset of 1."""
    a, b = (np.asarray(v, float) for v in (simulated, real))
    n, m, size = len(a), len(b), a.shape[1]

    def kernel(p, q):
        return (p @ q.T / size + offset) ** degree

    def others(p):
        k = kernel(p, p)
        return (k.sum() - np.trace(k)) / (len(p) * (len(p) - 1))

    return float(others(a) + others(b) - 2 * kernel(a, b).sum() / (n * m))
