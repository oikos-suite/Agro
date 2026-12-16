#!/usr/bin/env python3
"""Renders the promo image in the README, in the suite's README style: devices standing
upright, each on a soft halo of its own screen's most vivid colour, over a light ground with a fine
dot grid. Run from the repository root:

    python3 scripts/promo/render.py

Needs Pillow. Every screen is a real capture: Agro's dashboard from docs/assets/shots and Wanda's
screens from docs/assets/shots/wanda (the site's set, light and dark).
"""
from pathlib import Path

from PIL import Image, ImageDraw, ImageFilter

W, H = 1600, 1000
SHOTS = Path("docs/assets/shots")
OUT = Path("docs/assets/mockups")
BODY, HAIRLINE = (24, 26, 28, 255), (255, 255, 255, 200)


def ground():
    """A soft top-to-bottom light."""
    canvas = Image.new("RGB", (W, H), (252, 252, 253))
    canvas.paste((244, 244, 247), mask=Image.linear_gradient("L").resize((W, H)))
    return canvas.convert("RGBA")


def dots(canvas):
    """A dot every 22 px, darkening whatever is under it a little, halos included."""
    grid = Image.new("L", (W, H), 0)
    draw = ImageDraw.Draw(grid)
    for y in range(0, H, 22):
        for x in range(0, W, 22):
            draw.rectangle((x, y, x + 1, y + 1), fill=255)
    darker = canvas.point(lambda v: int(v * 0.93))
    return Image.composite(darker, canvas, grid)


def vivid(shot):
    """The screen's main colour: the commonest hue among its vivid pixels, so a blue sky and a
    yellow sun give blue, not the grey their mean would be."""
    small = Image.open(SHOTS / shot).convert("RGB").resize((108, 240))
    rgb, hsv = small.tobytes(), small.convert("HSV").tobytes()
    lively = [(tuple(rgb[i:i + 3]), hsv[i] * 12 // 256) for i in range(0, len(rgb), 3)
              if hsv[i + 1] > 90 and hsv[i + 2] > 80]
    if not lively:
        return (190, 190, 200)
    counts = [0] * 12
    for _, hue_bin in lively:
        counts[hue_bin] += 1
    chosen = [rgb for rgb, hue_bin in lively if hue_bin == counts.index(max(counts))]
    mean = tuple(sum(channel) // len(chosen) for channel in zip(*chosen))
    hue, sat, _ = Image.new("RGB", (1, 1), mean).convert("HSV").getpixel((0, 0))
    # As a glow, not a stain: always saturated and bright, whatever the screen's own shade.
    return Image.new("HSV", (1, 1), (hue, max(sat, 150), 235)).convert("RGB").getpixel((0, 0))


def halos(canvas, devices):
    """A wide, soft glow behind each device, in its screen's colour, drawn and blurred at quarter size."""
    layer = Image.new("RGBA", (W // 4, H // 4), (0, 0, 0, 0))
    for shot, body, x, y in devices:
        glow = Image.new("RGBA", layer.size, (0, 0, 0, 0))
        box = ((x - 170) // 4, (y - 70) // 4, (x + body.width + 170) // 4, (y + body.height + 160) // 4)
        ImageDraw.Draw(glow).ellipse(box, fill=vivid(shot) + (165,))
        layer.alpha_composite(glow.filter(ImageFilter.GaussianBlur(24)))
    canvas.alpha_composite(layer.resize((W, H), Image.BICUBIC))


def rounded(image, radius):
    mask = Image.new("L", image.size, 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, image.width - 1, image.height - 1), radius, fill=255)
    image = image.convert("RGBA")
    image.putalpha(mask)
    return image


def phone(shot, height):
    """The screenshot in a thin dark body with a light hairline, as a phone seen from the front."""
    screen = Image.open(SHOTS / shot).convert("RGB")
    screen = screen.resize((round(height * screen.width / screen.height), height), Image.LANCZOS)
    bezel, radius = 10, int(height * 0.055)
    body = Image.new("RGBA", (screen.width + 2 * bezel, height + 2 * bezel), (0, 0, 0, 0))
    draw = ImageDraw.Draw(body)
    draw.rounded_rectangle((0, 0, body.width - 1, body.height - 1), radius + bezel, fill=BODY)
    draw.rounded_rectangle((1, 1, body.width - 2, body.height - 2), radius + bezel - 1, outline=HAIRLINE, width=2)
    body.alpha_composite(rounded(screen, radius), (bezel, bezel))
    return body


def window(shot, width):
    """A browser window around the screenshot: a light title bar with three dots and an address pill."""
    page = Image.open(SHOTS / shot).convert("RGB")
    page = page.resize((width, round(width * page.height / page.width)), Image.LANCZOS)
    bar, radius = 44, 22
    frame = Image.new("RGBA", (width, page.height + bar), (243, 242, 247, 255))
    frame.paste(page, (0, bar))
    frame = rounded(frame, radius)
    draw = ImageDraw.Draw(frame)
    for i in range(3):
        draw.ellipse((22 + i * 22, 16, 34 + i * 22, 28), fill=(205, 202, 214))
    draw.rounded_rectangle((width // 2 - 150, 10, width // 2 + 150, 34), 12, fill=(255, 255, 255))
    draw.rounded_rectangle((0, 0, width - 1, frame.height - 1), radius, outline=(0, 0, 0, 30), width=1)
    return frame


def place(canvas, body, x, y):
    """Sets a device down at (x, y) with a soft shadow under it, blurred at quarter size."""
    pad = 84
    alpha = body.getchannel("A").point(lambda v: int(v * 0.18))
    spread = Image.new("L", (body.width + 2 * pad, body.height + 2 * pad), 0)
    spread.paste(alpha, (pad, pad))
    spread = spread.resize((spread.width // 4, spread.height // 4)).filter(ImageFilter.GaussianBlur(7))
    spread = spread.resize((body.width + 2 * pad, body.height + 2 * pad))
    dark = Image.new("RGBA", spread.size, (0, 0, 0, 255))
    dark.putalpha(spread)
    canvas.alpha_composite(dark, (x - pad, y - pad + 30))
    canvas.alpha_composite(body, (x, y))


def save(canvas, name):
    canvas.convert("RGB").save(OUT / name, quality=90, progressive=True)
    print(OUT / name)


def render():
    # Agro: one account behind every device, its dashboard counting plays from all of them.
    devices = [
        ("agro-dashboard.webp", window("agro-dashboard.webp", 1120), 240, 70),
        ("wanda/light/home-playing.webp", phone("wanda/light/home-playing.webp", 640), 110, 300),
        ("wanda/dark/player.webp", phone("wanda/dark/player.webp", 640), 1186, 260),
    ]
    c = ground()
    halos(c, devices)
    c = dots(c)
    for _, body, x, y in devices:
        place(c, body, x, y)
    save(c, "promo-agro-devices.jpg")


if __name__ == "__main__":
    render()
