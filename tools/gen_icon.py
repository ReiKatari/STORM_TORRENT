# -*- coding: utf-8 -*-
"""Generate STORM TORRENT application icons from the approved STORM PRISM 5.0.0
pbr_miniature_3d Nano Banana master (T125 / K55 / G-STORM-ARTIST-ALWAYS-ON).
Crops strictly to the metallic chrome chassis rim (excluding soft bottom drop shadow),
normalizes to exact 1:1 square for screw symmetry, uses smooth 4x supersampled corner
mask with zero dark halo and zero RGB > 20 on transparent pixels, and pure progressive
Lanczos downscale for crisp ICO layers (no UnsharpMask speckle artifacts).
"""
from __future__ import annotations

import pathlib
import struct
from io import BytesIO

import numpy as np
from PIL import Image, ImageDraw

ROOT = pathlib.Path(__file__).resolve().parent.parent
MASTER = pathlib.Path(
    r"F:\STORM TEAM\standards\assets\app_icons\storm_torrent_pbr_3d_1024.png"
)
ASSETS_DIR = ROOT / "assets"
RES_DIR = ROOT / "android" / "app" / "src" / "main" / "res"


def detect_chassis_bbox(img_rgba: Image.Image) -> tuple[int, int, int, int]:
    """Detect exact metallic chassis bevel bounding box, excluding soft drop shadows."""
    arr = np.asarray(img_rgba, dtype=np.int16)
    bg = np.median(
        np.concatenate(
            [
                arr[:16, :16, :3].reshape(-1, 3),
                arr[:16, -16:, :3].reshape(-1, 3),
                arr[-16:, :16, :3].reshape(-1, 3),
                arr[-16:, -16:, :3].reshape(-1, 3),
            ],
            axis=0,
        ),
        axis=0,
    )
    # Exact outer metallic housing bounds: sharp edge above uniform dark canvas (diff >= 12),
    # stopping before the soft drop shadow (y=904 drops back to 4.0).
    diff = np.max(np.abs(arr[:, :, :3] - bg), axis=2)
    top_y = next((y for y in range(20, 260) if float(np.median(diff[y, 260:764])) >= 30.0), 82)
    # Bottom edge: scan upward from below the housing until the sharp outer rim (y~903),
    # specifically rejecting the very faint shadow plateau (med < 12).
    bot_y = next((y for y in range(1004, 760, -1) if float(np.median(diff[y, 260:764])) >= 13.0), 903) + 1
    left_x = next((x for x in range(20, 260) if float(np.median(diff[260:764, x])) >= 18.0), 90)
    right_x = next((x for x in range(1004, 760, -1) if float(np.median(diff[260:764, x])) >= 20.0), 912) + 1
    # Guard against bottom shadow asymmetry: keep exact outer housing [left_x, top_y, right_x, bot_y]
    assert (right_x - left_x) > 700 and (bot_y - top_y) > 700, f"Unexpected chassis bbox: {left_x},{top_y},{right_x},{bot_y}"
    return left_x, top_y, right_x, bot_y


def enforce_clean_alpha_rgb(img: Image.Image) -> Image.Image:
    arr = np.asarray(img.convert("RGBA")).copy()
    arr[arr[:, :, 3] == 0, :3] = 0
    return Image.fromarray(arr, mode="RGBA")


def make_clean_cutout(tile_rgb: Image.Image, corner_ratio: float = 0.115) -> Image.Image:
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


def progressive_lanczos(img: Image.Image, target_size: int) -> Image.Image:
    """Halve smoothly with Lanczos before final step for crisp artifact-free small icons."""
    cur = img.convert("RGBA")
    while cur.width > target_size * 2:
        nxt = max(target_size, cur.width // 2)
        cur = enforce_clean_alpha_rgb(cur.resize((nxt, nxt), Image.Resampling.LANCZOS))
    if cur.width != target_size or cur.height != target_size:
        cur = enforce_clean_alpha_rgb(cur.resize((target_size, target_size), Image.Resampling.LANCZOS))
    return cur


def build_ico(tile_rgba: Image.Image, out_ico: pathlib.Path) -> None:
    sizes = [256, 128, 64, 48, 32, 24, 16]
    entries = []
    payloads = []
    offset = 6 + 16 * len(sizes)
    for sz in sizes:
        if sz >= 48:
            inner = max(sz - (8 if sz == 256 else 4 if sz == 128 else 2), int(round(sz * 0.96)))
            base = progressive_lanczos(tile_rgba, inner)
            im = Image.new("RGBA", (sz, sz), (0, 0, 0, 0))
            off = (sz - inner) // 2
            im.paste(base, (off, off), base)
            im = enforce_clean_alpha_rgb(im)
        else:
            # Pure smooth progressive Lanczos, zero UnsharpMask speckle noise
            im = progressive_lanczos(tile_rgba, sz)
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
    bbox = detect_chassis_bbox(raw)
    print(f"Detected exact chassis rim bbox: {bbox} ({bbox[2]-bbox[0]}x{bbox[3]-bbox[1]})")
    cropped = raw.crop(bbox)
    # Trim 1px soft anti-alias outer edge, then normalize to exact 1:1 square
    if cropped.width > 600 and cropped.height > 600:
        cropped = cropped.crop((1, 1, cropped.width - 1, cropped.height - 1))
    tile_sq_rgb = cropped.resize((822, 822), Image.Resampling.LANCZOS)
    tile_rgba = make_clean_cutout(tile_sq_rgb, corner_ratio=0.095)

    # Desktop & Repo 1024x1024 (centered 960x960 with exact 32px transparent margin on all 4 sides)
    icon_1024 = place_centered(1024, tile_rgba, 960)
    icon_128 = progressive_lanczos(icon_1024, 128)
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
        progressive_lanczos(icon_1024, sz).save(d / "ic_launcher.png", optimize=True)
        progressive_lanczos(round_1024, sz).save(d / "ic_launcher_round.png", optimize=True)

    place_centered(432, tile_rgba, 276).save(
        RES_DIR / "drawable" / "ic_launcher_foreground.png", format="PNG", optimize=True
    )
    (RES_DIR / "values" / "colors.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<resources>\n'
        '    <color name="ic_launcher_bg">#080c17</color>\n'
        '</resources>\n',
        encoding="utf-8",
    )

    # Programmatic checks
    for p in [
        ASSETS_DIR / "icon.png",
        ASSETS_DIR / "icon_128.png",
        ROOT / "logo.png",
        RES_DIR / "drawable" / "ic_launcher_foreground.png",
        *RES_DIR.glob("mipmap-*/ic_launcher*.png"),
    ]:
        arr = np.asarray(Image.open(p).convert("RGBA"))
        bad = int(((arr[:, :, 3] == 0) & (arr[:, :, :3].max(axis=2) > 20)).sum())
        assert bad == 0, f"{p.name}: {bad} transparent pixels with RGB > 20"

    print("Exported symmetric STORM PRISM 5.0.0 pbr_miniature_3d icons (0 RGB>20 on alpha=0).")


if __name__ == "__main__":
    main()
