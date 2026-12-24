"""Match a simulated section to a photograph, and measure how close they are."""
import numpy as np

KNEE = 0.75
CONTRASTS = np.arange(0.7, 2.21, 0.1)


def _linear(srgb):
    v = np.asarray(srgb, float) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def _encode(v):
    v = np.clip(v, 0, 1)
    return 255 * np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def _tone(v):
    soft = KNEE + (1 - KNEE) * (1 - np.exp(-np.maximum(v - KNEE, 0) / (1 - KNEE)))
    return np.where(v < KNEE, v, soft)


def _quantiles(image, count=101):
    pixels = np.asarray(image).reshape(-1, 3)
    return np.quantile(pixels, np.linspace(0.005, 0.995, count), axis=0)


def fit_camera(section, photo, mode="ppl", stage_deg=0.0):
    """Exposure, tint and contrast that bring `section.image(mode)` closest to the photograph.

    Compares the distributions of tones, not pixels: the two sections hold different grains.
    Returns keyword arguments for `section.image`.
    """
    target = _quantiles(photo)
    # Dim enough to stay on the straight part of the tone curve.
    dim = 0.3
    plain = section.image(
        mode, stage_deg, exposure=dim, noise=0.0, vignetting=0.0, tint=[1.0, 1.0, 1.0]
    )
    tones = _quantiles(_linear(plain) / dim)
    best = None
    for contrast in CONTRASTS:
        low, high = np.full(3, 1e-3), np.full(3, 30.0)
        # Error of the mean tone grows with the gain: bisection, one gain per channel.
        for _ in range(40):
            gain = np.sqrt(low * high)
            bright = _encode(_tone((tones * gain) ** contrast)).mean(0) > target.mean(0)
            high, low = np.where(bright, gain, high), np.where(bright, low, gain)
        error = np.abs(_encode(_tone((tones * gain) ** contrast)) - target).mean()
        if best is None or error < best[0]:
            best = error, contrast, gain
    _, contrast, gain = best
    exposure = float(gain.max())
    return {
        "exposure": exposure,
        "tint": [float(g / exposure) for g in gain],
        "contrast": float(contrast),
    }


def _grey(image):
    return np.asarray(image, float) @ [0.2126, 0.7152, 0.0722]


def edge_density(image, threshold=18):
    """Share of the pixels that lie on a visible edge."""
    down, across = np.gradient(_grey(image))
    return float((np.hypot(down, across) > threshold).mean())


def grain_scale(image):
    """Distance in pixels at which brightness stops resembling itself (autocorrelation of 0.3)."""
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
    below = np.flatnonzero(curve < 0.3 * curve[0])
    return float(below[0]) if len(below) else float(len(curve))


def compare(image, photo):
    """How far a simulated image is from a photograph taken at the same scale.

    `tones`: mean gap between the two distributions of tones, out of 255.
    `edges` and `grains`: edge density and grain scale, simulated over real. 1 is a perfect match.
    """
    return {
        "tones": float(np.abs(_quantiles(image) - _quantiles(photo)).mean()),
        "edges": edge_density(image) / max(edge_density(photo), 1e-6),
        "grains": grain_scale(image) / grain_scale(photo),
    }
