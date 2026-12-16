"""The ground of the suite's README images: the product's colour, deepened, with film grain, faint
concentric arcs rising from below, the product's name as a ribbon along the top and bottom edges,
and Oikos scalloped shapes, some solid behind the devices and some as frosted glass in front.

Used by render.py. Needs Pillow.
"""
import math

from PIL import Image, ImageChops, ImageDraw, ImageFilter, ImageFont

W, H = 1600, 1000
FONT = "dashboard/public/fonts/google-sans-flex.ttf"

# base: the ground; glow: a soft light in its upper right; light: arcs, ribbon and shapes.
AGRO = dict(base=(78, 50, 160), glow=(122, 92, 214), light=(208, 188, 255))


def ground(tone):
    canvas = Image.new("RGBA", (W, H), tone["base"] + (255,))
    glow = Image.new("RGBA", (W // 4, H // 4), (0, 0, 0, 0))
    ImageDraw.Draw(glow).ellipse((W // 4 * 0.45, -H // 4 * 0.5, W // 4 * 1.3, H // 4 * 0.75), fill=tone["glow"] + (200,))
    canvas.alpha_composite(glow.filter(ImageFilter.GaussianBlur(40)).resize((W, H), Image.BICUBIC))
    return canvas


def arcs(canvas, tone):
    """Rings every 72 px around a point below the bottom edge, like sound spreading upwards."""
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    cx, cy = W * 0.5, H * 1.3
    for r in range(380, 2000, 72):
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), outline=tone["light"] + (60,), width=3)
    canvas.alpha_composite(layer.filter(ImageFilter.GaussianBlur(1.0)))


def ribbon(canvas, tone, word):
    """The name in spaced capitals along the top and bottom edges, the bottom row offset."""
    layer = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    draw = ImageDraw.Draw(layer)
    font = ImageFont.truetype(FONT, 19)
    font.set_variation_by_axes([650, 65])
    text = f"{word.upper()}   •   " * 40
    for y, x in ((20, -60), (H - 42, -160)):
        for char in text:
            draw.text((x, y), char, font=font, fill=tone["light"] + (88,))
            x += font.getlength(char) + 3
            if x > W:
                break
    canvas.alpha_composite(layer)


def scallop(size, lobes, depth, turn):
    """An Oikos scalloped shape as a mask: a circle whose edge swells into `lobes` soft bumps."""
    big = size * 4
    mask = Image.new("L", (big, big), 0)
    points = []
    for i in range(720):
        t = 2 * math.pi * i / 720
        r = big / 2 * (1 - depth) * (1 + depth * math.cos(lobes * (t + turn)))
        points.append((big / 2 + r * math.cos(t), big / 2 + r * math.sin(t)))
    ImageDraw.Draw(mask).polygon(points, fill=255)
    return mask.resize((size, size), Image.LANCZOS)


def shape(canvas, tone, x, y, size, lobes, depth, turn):
    """A solid shape in the light tone, set behind the devices."""
    mask = scallop(size, lobes, depth, turn).point(lambda v: v * 150 // 255).filter(ImageFilter.GaussianBlur(2))
    layer = Image.new("RGBA", (size, size), tone["light"] + (0,))
    layer.putalpha(mask)
    canvas.alpha_composite(layer, (x, y))


def glass(canvas, tone, x, y, size, lobes, depth, turn):
    """A frosted-glass shape over whatever is under it: blurred, tinted, with a faint bright rim."""
    mask = scallop(size, lobes, depth, turn)
    under = canvas.crop((x, y, x + size, y + size)).filter(ImageFilter.GaussianBlur(16))
    under.alpha_composite(Image.new("RGBA", (size, size), tone["light"] + (90,)))
    under.putalpha(mask.filter(ImageFilter.GaussianBlur(1.2)))
    canvas.alpha_composite(under, (x, y))
    rim = Image.new("RGBA", (size, size), (255, 255, 255, 0))
    rim.putalpha(ImageChops.subtract(mask, mask.filter(ImageFilter.MinFilter(5))).point(lambda v: v * 70 // 255))
    canvas.alpha_composite(rim, (x, y))


def grain(canvas, sigma=11):
    """Film grain: grey noise added around zero to every channel."""
    noise = Image.effect_noise((W, H), sigma)
    grey = Image.merge("RGB", (noise, noise, noise))
    return ImageChops.add(canvas.convert("RGB"), grey, 1.0, -128).convert("RGBA")
