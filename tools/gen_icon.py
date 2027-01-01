# -*- coding: utf-8 -*-
"""Generate STORM TORRENT application icons from the approved STORM TEAM
studio_sculpture_3d (Variant 5) Nano Banana master (T125 / K55 / G-STORM-ARTIST-ALWAYS-ON).
Cleanly removes the uniform deep-midnight exterior background via BFS flood-fill
while preserving the hollow hexagonal cavity dark interior for crisp contrast on
both STORM MIDNIGHT and STORM DAY themes. Exports:
- assets/icon.png (1024x1024 RGBA)
- logo.png (1024x1024 RGBA, repository root)
- assets/icon_128.png (128x128 RGBA)
- assets/AppIcon.ico (all 9 canonical square layers: 256,128,64,48,40,32,24,20,16)
- Android mipmap-{mdpi..xxxhdpi} + adaptive foreground + values/colors.xml
"""
from __future__ import annotations

import pathlib
import struct
from collections import deque
from io import BytesIO

import numpy as np
from PIL import Image, ImageDraw, ImageFilter

ROOT = pathlib.Path(__file__).resolve().parent.parent
MASTER = pathlib.Path(
    r"F:\STORM TEAM\standards\assets\app_icons\storm_torrent_studio_sculpture_3d_1024.png"
)
ASSETS_DIR = ROOT / "assets"
RES_DIR = ROOT / "android" / "app" / "src" / "main" / "res"


def enforce_clean_alpha_rgb(img: Image.Image) -> Image.Image:
    arr = np.asarray(img.convert("RGBA")).copy()
    arr[arr[:, :, 3] == 0, :3] = 0
    return Image.fromarray(arr, mode="RGBA")


def extract_sculpture_rgba(img_rgba: Image.Image) -> Image.Image:
    """Remove exterior deep-midnight background using border BFS flood-fill +
    smooth anti-aliased edge feathering + gentle color decontamination.
    Preserves the dark interior inside the hexagonal P2P ring so the cyan-gold
    bolt keeps high contrast on both dark and white backgrounds.
    """
    arr = np.asarray(img_rgba.convert("RGBA"), dtype=np.float32)
    rgb = arr[:, :, :3]
    h, w, _ = rgb.shape

    corners = np.concatenate(
        [
            rgb[:20, :20].reshape(-1, 3),
            rgb[:20, -20:].reshape(-1, 3),
            rgb[-20:, :20].reshape(-1, 3),
            rgb[-20:, -20:].reshape(-1, 3),
        ],
        axis=0,
    )
    bg = np.median(corners, axis=0)
    # Distance from dark midnight background
    diff = np.max(np.abs(rgb - bg), axis=2)

    # Reject faint bottom ambient floor glow separately: pixels far from the tray
    # with low luminance drop cleanly out via exterior flood-fill threshold 26.
    low_thr = 26.0
    ext = np.zeros((h, w), dtype=bool)
    q: deque[tuple[int, int]] = deque()
    for x in range(w):
        if diff[0, x] <= low_thr:
            ext[0, x] = True
            q.append((0, x))
        if diff[h - 1, x] <= low_thr:
            ext[h - 1, x] = True
            q.append((h - 1, x))
    for y in range(h):
        if diff[y, 0] <= low_thr and not ext[y, 0]:
            ext[y, 0] = True
            q.append((y, 0))
        if diff[y, w - 1] <= low_thr and not ext[y, w - 1]:
            ext[y, w - 1] = True
            q.append((y, w - 1))

    # Treat the soft diffuse contact shadow around/under the metallic tray rim
    # (y > 820, muted dark gray-blue with low chroma) as exterior.
    # For the bottom-left floor shadow pocket (x < 330, y > 830, well below the cyan arrow),
    # clip the soft floor glow cleanly so the tray silhouette is razor-sharp on white & dark.
    chroma = rgb.max(axis=2) - rgb.min(axis=2)
    lum = rgb.mean(axis=2)
    yy = np.arange(h)[:, None]
    xx = np.arange(w)[None, :]
    # Exact tray left/right outer slant boundaries in master 1024x1024 coordinates:
    # Tray left wall sits around x=316..322; right wall around x=695..704; bottom rim ends y~905.
    shadow_floor = (
        ((yy > 825) & (chroma < 26.0) & (lum < 68.0))
        | ((yy > 835) & (xx < 320) & (lum < 95.0))
        | ((yy > 835) & (xx > 704) & (lum < 95.0))
        | ((yy > 904) & (lum < 90.0))
    )

    while q:
        y, x = q.popleft()
        for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
            ny, nx = y + dy, x + dx
            if 0 <= ny < h and 0 <= nx < w and not ext[ny, nx]:
                if diff[ny, nx] <= low_thr or shadow_floor[ny, nx]:
                    ext[ny, nx] = True
                    q.append((ny, nx))

    # Remove tiny stray isolated specks/islands (keep connected components >= 1500 px)
    fg_bool = ~ext
    visited = np.zeros((h, w), dtype=bool)
    clean_fg = np.zeros((h, w), dtype=bool)
    for y0 in range(h):
        row = fg_bool[y0]
        if not np.any(row):
            continue
        for x0 in np.where(row & ~visited[y0])[0]:
            comp: list[tuple[int, int]] = []
            cq: deque[tuple[int, int]] = deque([(y0, int(x0))])
            visited[y0, int(x0)] = True
            while cq:
                cy, cx = cq.popleft()
                comp.append((cy, cx))
                for dy, dx in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                    ny, nx = cy + dy, cx + dx
                    if 0 <= ny < h and 0 <= nx < w and fg_bool[ny, nx] and not visited[ny, nx]:
                        visited[ny, nx] = True
                        cq.append((ny, nx))
            if len(comp) >= 1500:
                for cy, cx in comp:
                    clean_fg[cy, cx] = True

    fg = clean_fg.astype(np.uint8) * 255
    mask_img = Image.fromarray(fg, mode="L")
    # Trim 1px dark rim fringe and build smooth feathered anti-aliased edge
    eroded = mask_img.filter(ImageFilter.MinFilter(3))
    alpha_arr = np.asarray(mask_img, dtype=np.float32)
    eroded_arr = np.asarray(eroded, dtype=np.float32)
    border = (alpha_arr > 0) & (eroded_arr == 0)

    out_alpha = alpha_arr.copy()
    ramp = np.clip((diff - 16.0) / (44.0 - 16.0), 0.0, 1.0) * 255.0
    out_alpha[border] = np.minimum(out_alpha[border], ramp[border])
    # Final 1-pass gentle AA blur strictly blended along boundary
    soft = np.asarray(Image.fromarray(out_alpha.astype(np.uint8), mode="L").filter(ImageFilter.GaussianBlur(0.8)), dtype=np.float32)
    near_edge = (np.asarray(mask_img.filter(ImageFilter.MaxFilter(3)), dtype=np.float32) > 0) & (eroded_arr == 0)
    out_alpha[near_edge] = soft[near_edge]
    out_alpha[eroded_arr == 255] = 255.0
    out_alpha[out_alpha < 14.0] = 0.0

    # Gentle color decontamination on semi-transparent edge pixels (removes dark-midnight halo on white bg)
    out_rgb = rgb.copy()
    semi = (out_alpha > 0.0) & (out_alpha < 250.0)
    if np.any(semi):
        a_norm = np.clip(out_alpha[semi] / 255.0, 0.15, 1.0)[:, None]
        decontam = (rgb[semi] - bg[None, :] * (1.0 - a_norm)) / a_norm
        out_rgb[semi] = np.clip(decontam, 0.0, 255.0)
    out_rgb[out_alpha == 0.0] = 0.0

    result = np.dstack([out_rgb.astype(np.uint8), out_alpha.astype(np.uint8)])
    return Image.fromarray(result, mode="RGBA")


def crop_to_content_and_center(sculpture: Image.Image, canvas_size: int = 1024, fill_ratio: float = 0.88) -> Image.Image:
    """Crop tightly to visible sculpture pixels, preserve aspect ratio, center symmetrically."""
    arr = np.asarray(sculpture)
    ys, xs = np.where(arr[:, :, 3] >= 24)
    assert len(xs) > 0 and len(ys) > 0, "Empty sculpture after background removal!"
    x0, x1 = int(xs.min()), int(xs.max()) + 1
    y0, y1 = int(ys.min()), int(ys.max()) + 1
    cropped = sculpture.crop((x0, y0, x1, y1))
    cw, ch = cropped.size
    print(f"Tight sculpture bbox: ({x0},{y0},{x1},{y1}) -> {cw}x{ch}")

    target_max = int(round(canvas_size * fill_ratio))
    scale = target_max / max(cw, ch)
    nw = max(1, int(round(cw * scale)))
    nh = max(1, int(round(ch * scale)))
    resized = cropped.resize((nw, nh), Image.Resampling.LANCZOS)

    canvas = Image.new("RGBA", (canvas_size, canvas_size), (0, 0, 0, 0))
    ox = (canvas_size - nw) // 2
    oy = (canvas_size - nh) // 2
    canvas.paste(resized, (ox, oy), resized)
    print(f"Placed on {canvas_size}x{canvas_size}: {nw}x{nh} at ({ox},{oy}) | L={ox} R={canvas_size-ox-nw} T={oy} B={canvas_size-oy-nh}")
    return enforce_clean_alpha_rgb(canvas)


def progressive_lanczos(img: Image.Image, target_size: int) -> Image.Image:
    cur = img.convert("RGBA")
    while cur.width > target_size * 2:
        nxt = max(target_size, cur.width // 2)
        cur = enforce_clean_alpha_rgb(cur.resize((nxt, nxt), Image.Resampling.LANCZOS))
    if cur.width != target_size or cur.height != target_size:
        cur = enforce_clean_alpha_rgb(cur.resize((target_size, target_size), Image.Resampling.LANCZOS))
    return cur


def build_ico(icon_1024: Image.Image, out_ico: pathlib.Path) -> None:
    """Build Windows AppIcon.ico with ALL 9 canonical square layers."""
    sizes = [256, 128, 64, 48, 40, 32, 24, 20, 16]
    entries = []
    payloads = []
    offset = 6 + 16 * len(sizes)
    for sz in sizes:
        im = progressive_lanczos(icon_1024, sz)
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
    print(f"Wrote 9-layer AppIcon.ico ({out_ico.stat().st_size} B): {sizes}")


def main() -> None:
    if not MASTER.is_file():
        raise FileNotFoundError(f"Approved studio_sculpture_3d master not found: {MASTER}")
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    raw = Image.open(MASTER).convert("RGBA")
    sculpture = extract_sculpture_rgba(raw)
    icon_1024 = crop_to_content_and_center(sculpture, canvas_size=1024, fill_ratio=0.90)
    icon_128 = progressive_lanczos(icon_1024, 128)

    icon_1024.save(ASSETS_DIR / "icon.png", format="PNG", optimize=True)
    icon_128.save(ASSETS_DIR / "icon_128.png", format="PNG", optimize=True)
    icon_1024.save(ROOT / "logo.png", format="PNG", optimize=True)
    build_ico(icon_1024, ASSETS_DIR / "AppIcon.ico")

    # Android mipmap icons (clean dark circular backdrop for round icons, transparent for standard)
    densities = {
        "mipmap-mdpi": 48,
        "mipmap-hdpi": 72,
        "mipmap-xhdpi": 96,
        "mipmap-xxhdpi": 144,
        "mipmap-xxxhdpi": 192,
    }
    circle_bg = Image.new("RGBA", (1024, 1024), (8, 7, 22, 255))
    inner_round = progressive_lanczos(icon_1024, 800)
    circle_bg.paste(inner_round, (112, 112), inner_round)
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

    # Adaptive foreground (432x432, safe-zone centered 288x288)
    fg_432 = Image.new("RGBA", (432, 432), (0, 0, 0, 0))
    fg_inner = progressive_lanczos(icon_1024, 296)
    off = (432 - 296) // 2
    fg_432.paste(fg_inner, (off, off), fg_inner)
    enforce_clean_alpha_rgb(fg_432).save(
        RES_DIR / "drawable" / "ic_launcher_foreground.png", format="PNG", optimize=True
    )
    (RES_DIR / "values" / "colors.xml").write_text(
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<resources>\n'
        '    <color name="ic_launcher_bg">#080716</color>\n'
        '</resources>\n',
        encoding="utf-8",
    )

    # Programmatic hygiene checks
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

    print("Exported STORM TEAM approved studio_sculpture_3d icons (9 ICO layers, 0 RGB>20 on alpha=0).")


if __name__ == "__main__":
    main()
