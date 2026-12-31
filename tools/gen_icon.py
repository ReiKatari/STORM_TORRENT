# -*- coding: utf-8 -*-
"""Generate STORM TORRENT application icons from the approved STORM PRISM 5.0.0
pbr_miniature_3d Nano Banana master (T125 / K55 / G-STORM-ARTIST-ALWAYS-ON).
No PIL/TTF logo synthesis; strictly exports the approved 1024x1024 master.
"""
from __future__ import annotations

import pathlib
import struct
from io import BytesIO

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parent.parent
MASTER = pathlib.Path(
    r"F:\STORM TEAM\standards\assets\app_icons\storm_torrent_pbr_3d_1024.png"
)
ASSETS_DIR = ROOT / "assets"
RES_DIR = ROOT / "android" / "app" / "src" / "main" / "res"


def detect_tile_bbox(img_rgba: Image.Image) -> tuple[int, int, int, int]:
    arr = np.asarray(img_rgba, dtype=np.int16)
    bg = np.median(
        np.concatenate(
            [
                arr[:20, :20, :3].reshape(-1, 3),
                arr[:20, -20:, :3].reshape(-1, 3),
                arr[-20:, :20, :3].reshape(-1, 3),
                arr[-20:, -20:, :3].reshape(-1, 3),
            ],
            axis=0,
        ),
        axis=0,
    )
    diff = np.max(np.abs(arr[:, :, :3] - bg), axis=2)
    mask = diff > 24
    ys = np.where(mask.sum(axis=1) > 180)[0]
    xs = np.where(mask.sum(axis=0) > 180)[0]
    x0, x1 = int(xs[0]), int(xs[-1]) + 1
    y0, y1 = int(ys[0]), int(ys[-1]) + 1
    side = max(x1 - x0, y1 - y0)
    cx = (x0 + x1) / 2.0
    cy = (y0 + y1) / 2.0
    sq_x0 = max(0, int(round(cx - side / 2.0)))
    sq_y0 = max(0, int(round(cy - side / 2.0)))
    return sq_x0, sq_y0, min(img_rgba.width, sq_x0 + side), min(img_rgba.height, sq_y0 + side)


def enforce_clean_alpha_rgb(img: Image.Image) -> Image.Image:
    arr = np.asarray(img.convert("RGBA")).copy()
    arr[arr[:, :, 3] == 0, :3] = 0
    return Image.fromarray(arr, mode="RGBA")


def make_clean_cutout(tile_rgb: Image.Image, corner_ratio: float = 0.095) -> Image.Image:
    w, h = tile_rgb.size
    scale = 4
    radius = int(round(min(w, h) * corner_ratio * scale))
    mask_hi = Image.new("L", (w * scale, h * scale), 0)
    ImageDraw.Draw(mask_hi).rounded_rectangle(
        (0, 0, w * scale - 1, h * scale - 1), radius=radius, fill=255
    )
    mask = mask_hi.resize((w, h), Image.Resampling.LANCZOS)
    out = tile_rgb.convert("RGBA")
    out.putalpha(mask)
    return enforce_clean_alpha_rgb(out)


def place_centered(canvas_size: int, tile_rgba: Image.Image, inner_size: int) -> Image.Image:
    canvas = Image.new("RGBA", (canvas_size, canvas_size), (0, 0, 0, 0))
    resized = tile_rgba.resize((inner_size, inner_size), Image.Resampling.LANCZOS)
    off = (canvas_size - inner_size) // 2
    canvas.paste(resized, (off, off), resized)
    return enforce_clean_alpha_rgb(canvas)


def build_ico(tile_rgba: Image.Image, out_ico: pathlib.Path) -> None:
    sizes = [256, 128, 64, 48, 32, 24, 16]
    entries = []
    payloads = []
    offset = 6 + 16 * len(sizes)
    for sz in sizes:
        if sz >= 48:
            inner = max(sz - (8 if sz == 256 else 4 if sz == 128 else 2), int(round(sz * 0.94)))
            im = place_centered(sz, tile_rgba, inner)
        else:
            im = enforce_clean_alpha_rgb(tile_rgba.resize((sz, sz), Image.Resampling.LANCZOS))
            im = im.filter(
                ImageFilter.UnsharpMask(radius=0.8, percent=70 if sz == 32 else 95, threshold=2)
            )
            im = enforce_clean_alpha_rgb(im)
        buf = BytesIO()
        im.save(buf, format="PNG", optimize=True)
        data = buf.getvalue()
        dim_byte = 0 if sz == 256 else sz
        entries.append(
            struct.pack("<BBBBHHII", dim_byte, dim_byte, 0, 0, 1, 32, len(data), offset)
        )
        payloads.append(data)
        offset += len(data)
    out_ico.write_bytes(
        struct.pack("<HHH", 0, 1, len(sizes)) + b"".join(entries) + b"".join(payloads)
    )


def main() -> None:
    if not MASTER.is_file():
        raise FileNotFoundError(f"Approved Nano Banana master icon not found: {MASTER}")
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    raw = Image.open(MASTER).convert("RGBA")
    tile_crop = raw.crop(detect_tile_bbox(raw))
    if tile_crop.width > 600:
        tile_crop = tile_crop.crop((2, 2, tile_crop.width - 2, tile_crop.height - 2))
    tile_rgba = make_clean_cutout(tile_crop, corner_ratio=0.095)

    icon_1024 = place_centered(1024, tile_rgba, 940)
    icon_128 = enforce_clean_alpha_rgb(icon_1024.resize((128, 128), Image.Resampling.LANCZOS))
    icon_1024.save(ASSETS_DIR / "icon.png", format="PNG", optimize=True)
    icon_128.save(ASSETS_DIR / "icon_128.png", format="PNG", optimize=True)
    icon_1024.save(ROOT / "logo.png", format="PNG", optimize=True)
    build_ico(tile_rgba, ASSETS_DIR / "AppIcon.ico")

    densities = {
        "mipmap-mdpi": 48,
        "mipmap-hdpi": 72,
        "mipmap-xhdpi": 96,
        "mipmap-xxhdpi": 144,
        "mipmap-xxxhdpi": 192,
    }
    circle_bg = Image.new("RGBA", (1024, 1024), (8, 12, 23, 255))
    inner_round = tile_rgba.resize((740, 740), Image.Resampling.LANCZOS)
    circle_bg.paste(inner_round, (142, 142), inner_round)
    cmask_hi = Image.new("L", (2048, 2048), 0)
    ImageDraw.Draw(cmask_hi).ellipse((24, 24, 2024, 2024), fill=255)
    round_1024 = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    round_1024.paste(circle_bg, (0, 0), cmask_hi.resize((1024, 1024), Image.Resampling.LANCZOS))
    round_1024 = enforce_clean_alpha_rgb(round_1024)

    for folder, sz in densities.items():
        d = RES_DIR / folder
        d.mkdir(parents=True, exist_ok=True)
        enforce_clean_alpha_rgb(icon_1024.resize((sz, sz), Image.Resampling.LANCZOS)).save(
            d / "ic_launcher.png", optimize=True
        )
        enforce_clean_alpha_rgb(round_1024.resize((sz, sz), Image.Resampling.LANCZOS)).save(
            d / "ic_launcher_round.png", optimize=True
        )

    place_centered(432, tile_rgba, 272).save(
        RES_DIR / "drawable" / "ic_launcher_foreground.png", format="PNG", optimize=True
    )
    (RES_DIR / "values" / "colors.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<resources>\n'
        '    <color name="ic_launcher_bg">#080c17</color>\n'
        '</resources>\n',
        encoding="utf-8",
    )
    print("Exported canonical STORM PRISM 5.0.0 pbr_miniature_3d icons.")


if __name__ == "__main__":
    main()
