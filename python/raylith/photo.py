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


def _fit_blur(section, photo, mode, stage_deg, fitted, most_px):
    """Blur of the objective that gives the picture the softness of the photograph."""
    target = softness(photo)
    low, high = 0.0, most_px * section.pixel_um
    for _ in range(5):
        middle = 0.5 * (low + high)
        image = section.image(mode, stage_deg, exposure=fitted["exposure"],
                              camera=fitted["camera"].replace(blur_um=middle))
        low, high = (middle, high) if softness(image) < target else (low, middle)
    return 0.5 * (low + high)


def _fit_tones(section, photo, mode, stage_deg, blur_um, contrasts, trim):
    """Exposure, tint and contrast that give the picture the tones of the photograph."""
    target = _quantiles(photo, trim)
    knee = section.rock.settings["sensor"]["knee"]
    # Dim enough to stay on the straight part of the tone curve.
    dim = 0.3
    plain = section.image(
        mode,
        stage_deg,
        exposure=dim,
        camera=Camera(blur_um=blur_um, noise=0, vignetting=0, tint=(1, 1, 1)),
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
        "camera": Camera(
            blur_um=blur_um,
            tint=[float(g / exposure) for g in gain],
            contrast=float(contrast),
        ),
    }


def fit_camera(section, photo, mode="ppl", stage_deg=0.0, *, contrasts=CONTRASTS, first_blur_um=0.7,
               most_blur_px=0.9, trim=0.005):
    """Exposure and camera (tint, contrast, blur) that bring `section.image(mode)` closest to the photograph.

    Compares the distributions of tones, not pixels: the two sections hold different grains.
    Returns the keyword arguments `exposure` and `camera` of `section.image`.

    `contrasts` are the ones tried. The search for the blur starts from `first_blur_um` and stops at `most_blur_px`.
    `trim`: share of the darkest and of the brightest pixels left out.
    """
    if not len(contrasts):
        raise RaylithError("contrasts must hold at least one value")
    fitted = _fit_tones(section, photo, mode, stage_deg, first_blur_um, contrasts, trim)
    # Blur mixes light and dark: the tones are fitted again after it.
    blur_um = _fit_blur(section, photo, mode, stage_deg, fitted, most_blur_px)
    return _fit_tones(section, photo, mode, stage_deg, blur_um, contrasts, trim)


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
