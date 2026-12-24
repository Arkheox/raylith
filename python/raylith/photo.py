"""Match a simulated section to a photograph, and measure how close they are."""
import numpy as np

from . import Camera

CONTRASTS = np.arange(0.7, 2.21, 0.1)


def _linear(srgb):
    v = np.asarray(srgb, float) / 255
    return np.where(v <= 0.04045, v / 12.92, ((v + 0.055) / 1.055) ** 2.4)


def _encode(v):
    v = np.clip(v, 0, 1)
    return 255 * np.where(v <= 0.0031308, 12.92 * v, 1.055 * v ** (1 / 2.4) - 0.055)


def _tone(v, knee):
    soft = knee + (1 - knee) * (1 - np.exp(-np.maximum(v - knee, 0) / (1 - knee)))
    return np.where(v < knee, v, soft)


def _quantiles(image, count=101):
    pixels = np.asarray(image).reshape(-1, 3)
    return np.quantile(pixels, np.linspace(0.005, 0.995, count), axis=0)


def softness(image):
    """Width of the sharpest edges: contrast 4 pixels apart over contrast 1 pixel apart, taken on
    the strongest edges only, so that calm areas do not count."""
    grey = _grey(image)

    def strongest(n):
        across, down = np.abs(grey[:, n:] - grey[:, :-n]), np.abs(grey[n:] - grey[:-n])
        return np.quantile(np.concatenate([across.ravel(), down.ravel()]), 0.995)

    return float(strongest(4) / max(strongest(1), 1e-6))


def _fit_blur(section, photo, mode, stage_deg, fitted):
    """Blur of the objective that gives the picture the softness of the photograph."""
    target = softness(photo)
    low, high = 0.0, 0.9 * section.pixel_um
    for _ in range(5):
        middle = 0.5 * (low + high)
        image = section.image(mode, stage_deg, exposure=fitted["exposure"],
                              camera=fitted["camera"].replace(blur_um=middle))
        low, high = (middle, high) if softness(image) < target else (low, middle)
    return 0.5 * (low + high)


def _fit_tones(section, photo, mode, stage_deg, blur_um):
    """Exposure, tint and contrast that give the picture the tones of the photograph."""
    target = _quantiles(photo)
    knee = section.rock.settings["sensor"]["knee"]
    # Dim enough to stay on the straight part of the tone curve.
    dim = 0.3
    plain = section.image(
        mode,
        stage_deg,
        exposure=dim,
        camera=Camera(blur_um=blur_um, noise=0, vignetting=0, tint=(1, 1, 1)),
    )
    tones = _quantiles(_linear(plain) / dim)
    best = None
    for contrast in CONTRASTS:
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


def fit_camera(section, photo, mode="ppl", stage_deg=0.0):
    """Exposure and camera (tint, contrast, blur) that bring `section.image(mode)` closest to the photograph.

    Compares the distributions of tones, not pixels: the two sections hold different grains.
    Returns the keyword arguments `exposure` and `camera` of `section.image`.
    """
    fitted = _fit_tones(section, photo, mode, stage_deg, 0.7)
    # Blur mixes light and dark: the tones are fitted again after it.
    blur_um = _fit_blur(section, photo, mode, stage_deg, fitted)
    return _fit_tones(section, photo, mode, stage_deg, blur_um)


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
