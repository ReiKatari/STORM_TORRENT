"""Generate STORM TORRENT application icons and logo matching STORM DS / STORM SNES neon line-art style."""

from __future__ import annotations

import math
import struct
from io import BytesIO
from pathlib import Path

from PIL import Image
from playwright.sync_api import sync_playwright

ROOT = Path(__file__).resolve().parent.parent
ASSETS_DIR = ROOT / "assets"


def _hex_points(cx: float, cy: float, r: float) -> list[tuple[float, float]]:
    pts: list[tuple[float, float]] = []
    for deg in (-90, -30, 30, 90, 150, 210):
        rad = math.radians(deg)
        pts.append((cx + r * math.cos(rad), cy + r * math.sin(rad)))
    return pts


def _arc_point(cx: float, cy: float, r: float, deg: float) -> tuple[float, float]:
    rad = math.radians(deg)
    return cx + r * math.cos(rad), cy + r * math.sin(rad)


def _arrow_head_path(
    cx: float,
    cy: float,
    r: float,
    end_deg: float,
    clockwise: bool,
    length: float = 28.0,
    spread_deg: float = 34.0,
) -> str:
    ex, ey = _arc_point(cx, cy, r, end_deg)
    rad = math.radians(end_deg)
    # Unit tangent along arc direction
    tx, ty = (-math.sin(rad), math.cos(rad)) if clockwise else (math.sin(rad), -math.cos(rad))
    # Backwards vector from tip
    bx, by = -tx, -ty
    a1 = math.radians(spread_deg)
    a2 = -a1
    x1 = ex + length * (bx * math.cos(a1) - by * math.sin(a1))
    y1 = ey + length * (bx * math.sin(a1) + by * math.cos(a1))
    x2 = ex + length * (bx * math.cos(a2) - by * math.sin(a2))
    y2 = ey + length * (bx * math.sin(a2) + by * math.cos(a2))
    return f"M {x1:.1f} {y1:.1f} L {ex:.1f} {ey:.1f} L {x2:.1f} {y2:.1f}"


def build_svg(*, rounded: bool = True, tray: bool = False, transparent_bg: bool = False) -> str:
    """Build 1024x1024 SVG in neon line-art style matching STORM DS / STORM SNES."""
    cx, cy = 512.0, 512.0

    # Proportions tuned for normal icon vs full-square logo vs 16/24px tray clarity
    if tray:
        rect_x, rect_y, rect_size, rect_rx = 20, 20, 984, 196
        rim_stroke = 12
        emblem_scale = 1.15
        hex_r = 264.0
        inner_r = 224.0
        arc_r = 358.0
        hex_stroke = 20.0
        arc_stroke = 20.0
        spoke_stroke = 0.0
        node_r = 16.0
        node_stroke = 0.0
        node_dot_r = 16.0
        chevron_stroke = 26.0
        cradle_stroke = 22.0
        bolt_scale = 1.30
        arrow_len = 38.0
    else:
        rect_x, rect_y, rect_size, rect_rx = 36, 36, 952, 190
        rim_stroke = 4.5
        emblem_scale = 1.0 if rounded else 1.05
        hex_r = 286.0
        inner_r = 224.0
        arc_r = 352.0
        hex_stroke = 10.5
        arc_stroke = 11.5
        spoke_stroke = 5.5
        node_r = 20.0
        node_stroke = 8.0
        node_dot_r = 7.0
        chevron_stroke = 14.0
        cradle_stroke = 11.5
        bolt_scale = 1.0
        arrow_len = 30.0

    pts = _hex_points(cx, cy, hex_r)
    hex_path = "M " + " L ".join(f"{x:.1f} {y:.1f}" for x, y in pts) + " Z"

    # Radial spokes from inner P2P circle to the 6 hexagonal peer nodes
    spoke_paths: list[str] = []
    if spoke_stroke > 0:
        for deg in (-90, -30, 30, 90, 150, 210):
            ix, iy = _arc_point(cx, cy, inner_r, deg)
            ox, oy = _arc_point(cx, cy, hex_r, deg)
            spoke_paths.append(f"M {ix:.1f} {iy:.1f} L {ox:.1f} {oy:.1f}")
    spokes_d = " ".join(spoke_paths)

    # Dual directional flow arcs:
    # Right side: Download arc sweeping clockwise downward (-56 deg -> +56 deg)
    dl_s = _arc_point(cx, cy, arc_r, -56)
    dl_e = _arc_point(cx, cy, arc_r, 56)
    dl_arc_d = f"M {dl_s[0]:.1f} {dl_s[1]:.1f} A {arc_r:.1f} {arc_r:.1f} 0 0 1 {dl_e[0]:.1f} {dl_e[1]:.1f}"
    dl_arrow_d = _arrow_head_path(cx, cy, arc_r, 56, clockwise=True, length=arrow_len, spread_deg=35.0)

    # Left side: Upload arc sweeping clockwise upward (124 deg -> 236 deg)
    ul_s = _arc_point(cx, cy, arc_r, 124)
    ul_e = _arc_point(cx, cy, arc_r, 236)
    ul_arc_d = f"M {ul_s[0]:.1f} {ul_s[1]:.1f} A {arc_r:.1f} {arc_r:.1f} 0 0 1 {ul_e[0]:.1f} {ul_e[1]:.1f}"
    ul_arrow_d = _arrow_head_path(cx, cy, arc_r, 236, clockwise=True, length=arrow_len, spread_deg=35.0)

    # Node core dot colors matched to vertical neon gradient
    node_dot_colors = [
        "#67FFFF",  # top (-90 deg)
        "#38BDF8",  # top-right (-30 deg)
        "#8B5CF6",  # bottom-right (30 deg)
        "#F472FF",  # bottom (90 deg)
        "#8B5CF6",  # bottom-left (150 deg)
        "#38BDF8",  # top-left (210 deg)
    ]

    nodes_svg = []
    for (nx, ny), dot_col in zip(pts, node_dot_colors):
        if node_stroke > 0:
            nodes_svg.append(
                f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="{node_r + 3:.1f}" fill="#060918"/>'
                f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="{node_r:.1f}" fill="#060918" '
                f'stroke="url(#neonVertGrad)" stroke-width="{node_stroke:.1f}"/>'
                f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="{node_dot_r:.1f}" fill="{dot_col}"/>'
            )
        else:
            nodes_svg.append(
                f'<circle cx="{nx:.1f}" cy="{ny:.1f}" r="{node_dot_r:.1f}" fill="{dot_col}"/>'
            )
    nodes_block = "\n      ".join(nodes_svg)

    # Central downward download chevron + cradle tray
    chevron_d = "M 380 518 L 512 648 L 644 518"
    cradle_d = "M 392 664 L 392 686 Q 392 706 412 706 L 612 706 Q 632 706 632 686 L 632 664"

    # Iconic STORM Electric Cyan lightning bolt centered at (512, 476)
    bolt_points = "538,324 442,486 502,486 482,630 582,462 522,462"

    if transparent_bg:
        bg_block = ""
        clip_open = "<g>"
        clip_close = "</g>"
        rim_block = ""
        clip_def = ""
    elif rounded:
        bg_block = f"""
  <g filter="url(#squircleShadow)">
    <rect x="{rect_x}" y="{rect_y}" width="{rect_size}" height="{rect_size}" rx="{rect_rx}" ry="{rect_rx}" fill="#060918"/>
  </g>"""
        clip_open = '<g clip-path="url(#squircleClip)">'
        clip_close = "</g>"
        rim_block = f"""
    <!-- Subtle thin neon rim border (clipped cleanly inside rounded square) -->
    <rect x="{rect_x + rim_stroke / 2:.2f}" y="{rect_y + rim_stroke / 2:.2f}"
          width="{rect_size - rim_stroke:.2f}" height="{rect_size - rim_stroke:.2f}"
          rx="{rect_rx - rim_stroke / 2:.2f}" ry="{rect_rx - rim_stroke / 2:.2f}"
          fill="none" stroke="url(#rimGrad)" stroke-width="{rim_stroke}" filter="url(#rimGlow)"/>"""
        clip_def = f"""
    <clipPath id="squircleClip">
      <rect x="{rect_x}" y="{rect_y}" width="{rect_size}" height="{rect_size}" rx="{rect_rx}" ry="{rect_rx}"/>
    </clipPath>"""
    else:
        bg_block = '<rect x="0" y="0" width="1024" height="1024" fill="#060918"/>'
        clip_open = "<g>"
        clip_close = "</g>"
        rim_block = ""
        clip_def = ""

    spokes_svg = ""
    if spokes_d:
        spokes_svg = f"""
      <!-- Inner P2P circular mesh + spokes -->
      <circle cx="512" cy="512" r="{inner_r:.1f}" fill="none" stroke="url(#neonVertGrad)"
              stroke-width="{spoke_stroke:.1f}" opacity="0.46"/>
      <path d="{spokes_d}" fill="none" stroke="url(#neonVertGrad)"
            stroke-width="{spoke_stroke:.1f}" stroke-linecap="round" opacity="0.54"/>"""

    glow_rects = ""
    if not transparent_bg:
        glow_rects = """
    <!-- Soft atmospheric dual-zone radial glow behind emblem -->
    <rect x="0" y="0" width="1024" height="1024" fill="url(#midBlueGlow)"/>
    <rect x="0" y="0" width="1024" height="1024" fill="url(#topCyanGlow)"/>
    <rect x="0" y="0" width="1024" height="1024" fill="url(#bottomPurpleGlow)"/>"""

    return f"""<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="1024" height="1024">
  <defs>
    <!-- Atmospheric cyan-top / royal-blue-mid / purple-bottom radial glows -->
    <radialGradient id="topCyanGlow" cx="50%" cy="28%" r="48%">
      <stop offset="0%" stop-color="#00F0FF" stop-opacity="0.24"/>
      <stop offset="45%" stop-color="#0284C7" stop-opacity="0.11"/>
      <stop offset="100%" stop-color="#060918" stop-opacity="0"/>
    </radialGradient>

    <radialGradient id="midBlueGlow" cx="50%" cy="50%" r="44%">
      <stop offset="0%" stop-color="#3B82F6" stop-opacity="0.22"/>
      <stop offset="55%" stop-color="#1D4ED8" stop-opacity="0.09"/>
      <stop offset="100%" stop-color="#060918" stop-opacity="0"/>
    </radialGradient>

    <radialGradient id="bottomPurpleGlow" cx="50%" cy="74%" r="48%">
      <stop offset="0%" stop-color="#DF3BFF" stop-opacity="0.24"/>
      <stop offset="45%" stop-color="#7E22CE" stop-opacity="0.11"/>
      <stop offset="100%" stop-color="#060918" stop-opacity="0"/>
    </radialGradient>

    <!-- Signature vertical neon gradient: Electric Cyan -> Royal Blue -> Vivid Neon Magenta -->
    <linearGradient id="neonVertGrad" gradientUnits="userSpaceOnUse" x1="512" y1="152" x2="512" y2="872">
      <stop offset="0%" stop-color="#00F0FF"/>
      <stop offset="30%" stop-color="#0EA5E9"/>
      <stop offset="52%" stop-color="#3B82F6"/>
      <stop offset="74%" stop-color="#9333EA"/>
      <stop offset="100%" stop-color="#DF3BFF"/>
    </linearGradient>

    <!-- Subtle inner tube highlight gradient -->
    <linearGradient id="neonCoreGrad" gradientUnits="userSpaceOnUse" x1="512" y1="152" x2="512" y2="872">
      <stop offset="0%" stop-color="#B8FFFF"/>
      <stop offset="50%" stop-color="#93C5FD"/>
      <stop offset="100%" stop-color="#F5B8FF"/>
    </linearGradient>

    <!-- Thin neon rim border gradient -->
    <linearGradient id="rimGrad" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="#00F0FF" stop-opacity="0.58"/>
      <stop offset="50%" stop-color="#3B82F6" stop-opacity="0.42"/>
      <stop offset="100%" stop-color="#DF3BFF" stop-opacity="0.58"/>
    </linearGradient>

    <!-- Iconic bright Electric Cyan STORM lightning bolt gradient -->
    <linearGradient id="boltCyanGrad" x1="25%" y1="0%" x2="75%" y2="100%">
      <stop offset="0%" stop-color="#9EFFFF"/>
      <stop offset="42%" stop-color="#22F8FF"/>
      <stop offset="100%" stop-color="#00D8FF"/>
    </linearGradient>

    <filter id="squircleShadow" x="-10%" y="-10%" width="120%" height="120%">
      <feDropShadow dx="0" dy="3" stdDeviation="6" flood-color="#000000" flood-opacity="0.60"/>
    </filter>

    <filter id="rimGlow" x="-8%" y="-8%" width="116%" height="116%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="4" result="b"/>
      <feMerge>
        <feMergeNode in="b"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>

    <!-- Multi-layered Gaussian neon outer glow matching STORM DS / STORM SNES -->
    <filter id="neonGlow" x="-35%" y="-35%" width="170%" height="170%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="22" result="gOuter"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="8" result="gMid"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="2.5" result="gTight"/>
      <feMerge>
        <feMergeNode in="gOuter"/>
        <feMergeNode in="gMid"/>
        <feMergeNode in="gTight"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>

    <!-- Intense Electric Cyan bloom for central STORM bolt -->
    <filter id="boltGlow" x="-60%" y="-60%" width="220%" height="220%">
      <feGaussianBlur in="SourceGraphic" stdDeviation="24" result="bOuter"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="9" result="bMid"/>
      <feGaussianBlur in="SourceGraphic" stdDeviation="3" result="bInner"/>
      <feMerge>
        <feMergeNode in="bOuter"/>
        <feMergeNode in="bMid"/>
        <feMergeNode in="bInner"/>
        <feMergeNode in="SourceGraphic"/>
      </feMerge>
    </filter>

    <!-- Mask cutting a clean gap out of the chevron behind the central STORM bolt -->
    <mask id="boltCutoutMask">
      <rect x="0" y="0" width="1024" height="1024" fill="#FFFFFF"/>
      <g transform="translate(512,478) scale({bolt_scale:.3f}) translate(-512,-478)">
        <polygon points="{bolt_points}" fill="#000000" stroke="#000000" stroke-width="28" stroke-linejoin="round"/>
      </g>
    </mask>
    {clip_def}
  </defs>

  {bg_block}

  {clip_open}
    {glow_rects}

    <!-- NEON LINE-ART EMBLEM -->
    <g transform="translate(512,512) scale({emblem_scale:.3f}) translate(-512,-512)">
      <!-- Subtle dark interior polygon wash matching STORM DS/SNES filled wireframe look -->
      <path d="{hex_path}" fill="#0A1332" fill-opacity="0.34"/>

      <g filter="url(#neonGlow)">
        {spokes_svg}

        <!-- Outer Hexagonal P2P Torrent Ring -->
        <path d="{hex_path}" fill="none" stroke="url(#neonVertGrad)"
              stroke-width="{hex_stroke:.1f}" stroke-linejoin="round"/>
        <path d="{hex_path}" fill="none" stroke="url(#neonCoreGrad)"
              stroke-width="{max(2.0, hex_stroke * 0.28):.1f}" stroke-linejoin="round" opacity="0.48"/>

        <!-- Dual Directional P2P Flow Arcs (Download right + Upload left) -->
        <path d="{dl_arc_d}" fill="none" stroke="url(#neonVertGrad)"
              stroke-width="{arc_stroke:.1f}" stroke-linecap="round"/>
        <path d="{dl_arrow_d}" fill="none" stroke="url(#neonVertGrad)"
              stroke-width="{arc_stroke:.1f}" stroke-linecap="round" stroke-linejoin="round"/>

        <path d="{ul_arc_d}" fill="none" stroke="url(#neonVertGrad)"
              stroke-width="{arc_stroke:.1f}" stroke-linecap="round"/>
        <path d="{ul_arrow_d}" fill="none" stroke="url(#neonVertGrad)"
              stroke-width="{arc_stroke:.1f}" stroke-linecap="round" stroke-linejoin="round"/>

        <!-- Subtle bright inner cores on flow arcs -->
        <path d="{dl_arc_d}" fill="none" stroke="url(#neonCoreGrad)"
              stroke-width="{max(2.0, arc_stroke * 0.26):.1f}" stroke-linecap="round" opacity="0.45"/>
        <path d="{ul_arc_d}" fill="none" stroke="url(#neonCoreGrad)"
              stroke-width="{max(2.0, arc_stroke * 0.26):.1f}" stroke-linecap="round" opacity="0.45"/>

        <!-- 6 Glowing P2P Peer Nodes -->
        {nodes_block}

        <!-- Central Bold Downward Download Chevron + Cradle (masked cleanly around bolt) -->
        <g mask="url(#boltCutoutMask)">
          <path d="{chevron_d}" fill="none" stroke="url(#neonVertGrad)"
                stroke-width="{chevron_stroke:.1f}" stroke-linecap="round" stroke-linejoin="round"/>
          <path d="{chevron_d}" fill="none" stroke="url(#neonCoreGrad)"
                stroke-width="{max(2.5, chevron_stroke * 0.28):.1f}" stroke-linecap="round" stroke-linejoin="round" opacity="0.52"/>

          <path d="{cradle_d}" fill="none" stroke="url(#neonVertGrad)"
                stroke-width="{cradle_stroke:.1f}" stroke-linecap="round" stroke-linejoin="round"/>
          <path d="{cradle_d}" fill="none" stroke="url(#neonCoreGrad)"
                stroke-width="{max(2.0, cradle_stroke * 0.26):.1f}" stroke-linecap="round" stroke-linejoin="round" opacity="0.45"/>
        </g>
      </g>

      <!-- CENTRAL BRIGHT ELECTRIC CYAN STORM LIGHTNING BOLT -->
      <g transform="translate(512,478) scale({bolt_scale:.3f}) translate(-512,-478)">
        <!-- Glowing Electric Cyan bolt (pure neon aura, no dark outline halo) -->
        <g filter="url(#boltGlow)">
          <polygon points="{bolt_points}" fill="#00E5FF"/>
          <polygon points="{bolt_points}" fill="url(#boltCyanGrad)"/>
        </g>
        <!-- Crisp sharp edge highlight -->
        <polygon points="{bolt_points}" fill="none" stroke="#B8FFFF" stroke-width="2.5" stroke-linejoin="round" opacity="0.80"/>
      </g>
    </g>
    {rim_block}
  {clip_close}
</svg>
"""


def render_svg(page, svg: str) -> Image.Image:
    html = (
        "<!DOCTYPE html><html><head><meta charset='utf-8'>"
        "<style>html,body{margin:0;padding:0;background:transparent;overflow:hidden;}"
        "svg{display:block;width:2048px;height:2048px;}</style></head>"
        f"<body>{svg}</body></html>"
    )
    page.set_content(html)
    png_bytes = page.screenshot(type="png", omit_background=True)
    return Image.open(BytesIO(png_bytes)).convert("RGBA")


def build_ico(hi_res: Image.Image, tray_hi_res: Image.Image, out_ico: Path) -> None:
    """Pack crisp multi-layer ICO with PNG payloads for 16..256 px."""
    from PIL import ImageFilter
    sizes = [16, 20, 24, 32, 40, 48, 64, 128, 256]
    entries = []
    payloads = []
    offset = 6 + 16 * len(sizes)

    for s in sizes:
        src = tray_hi_res if s <= 24 else hi_res
        layer = src.resize((s, s), Image.Resampling.LANCZOS)
        if s <= 48:
            layer = layer.filter(ImageFilter.UnsharpMask(radius=0.6, percent=90, threshold=3))
        buf = BytesIO()
        layer.save(buf, format="PNG", optimize=True)
        data = buf.getvalue()
        w_byte = 0 if s >= 256 else s
        h_byte = 0 if s >= 256 else s
        entry = struct.pack(
            "<BBBBHHII",
            w_byte,
            h_byte,
            0,
            0,
            1,
            32,
            len(data),
            offset,
        )
        entries.append(entry)
        payloads.append(data)
        offset += len(data)

    header = struct.pack("<HHH", 0, 1, len(sizes))
    out_ico.write_bytes(header + b"".join(entries) + b"".join(payloads))


def generate_android_icons(master_1024: Image.Image, full_1024: Image.Image, fg_hi_res: Image.Image) -> None:
    """Generate Android mipmaps, round icons, adaptive foreground, and v26 adaptive XMLs."""
    from PIL import ImageDraw

    res_dir = ROOT / "android" / "app" / "src" / "main" / "res"
    densities = {
        "mipmap-mdpi": 48,
        "mipmap-hdpi": 72,
        "mipmap-xhdpi": 96,
        "mipmap-xxhdpi": 144,
        "mipmap-xxxhdpi": 192,
    }

    # Build crisp 1024x1024 circular icon from full-bleed background + master emblem
    circle_base = Image.new("RGBA", (1024, 1024), (6, 9, 24, 255))
    inner = full_1024.resize((920, 920), Image.Resampling.LANCZOS)
    circle_base.paste(inner, (52, 52), inner)
    mask_hi = Image.new("L", (2048, 2048), 0)
    draw = ImageDraw.Draw(mask_hi)
    draw.ellipse((24, 24, 2024, 2024), fill=255)
    mask = mask_hi.resize((1024, 1024), Image.Resampling.LANCZOS)
    round_1024 = Image.new("RGBA", (1024, 1024), (0, 0, 0, 0))
    round_1024.paste(circle_base, (0, 0), mask)

    for folder, size in densities.items():
        out_dir = res_dir / folder
        out_dir.mkdir(parents=True, exist_ok=True)
        launcher = master_1024.resize((size, size), Image.Resampling.LANCZOS)
        launcher_round = round_1024.resize((size, size), Image.Resampling.LANCZOS)
        launcher.save(out_dir / "ic_launcher.png", format="PNG", optimize=True)
        launcher_round.save(out_dir / "ic_launcher_round.png", format="PNG", optimize=True)

    # 432x432 padded adaptive icon foreground (safe zone ~67% = ~292px)
    drawable_dir = res_dir / "drawable"
    drawable_dir.mkdir(parents=True, exist_ok=True)
    fg_canvas = Image.new("RGBA", (432, 432), (0, 0, 0, 0))
    fg_emblem = fg_hi_res.resize((292, 292), Image.Resampling.LANCZOS)
    fg_canvas.paste(fg_emblem, (70, 70), fg_emblem)
    fg_canvas.save(drawable_dir / "ic_launcher_foreground.png", format="PNG", optimize=True)

    anydpi_dir = res_dir / "mipmap-anydpi-v26"
    anydpi_dir.mkdir(parents=True, exist_ok=True)
    adaptive_xml = (
        '<?xml version="1.0" encoding="utf-8"?>\n'
        '<adaptive-icon xmlns:android="http://schemas.android.com/apk/res/android">\n'
        '    <background android:drawable="@color/ic_launcher_bg" />\n'
        '    <foreground android:drawable="@drawable/ic_launcher_foreground" />\n'
        '</adaptive-icon>\n'
    )
    (anydpi_dir / "ic_launcher.xml").write_text(adaptive_xml, encoding="utf-8")
    (anydpi_dir / "ic_launcher_round.xml").write_text(adaptive_xml, encoding="utf-8")
    print(f"Generated Android icons in: {res_dir}")


def main() -> None:
    ASSETS_DIR.mkdir(parents=True, exist_ok=True)
    icon_svg = build_svg(rounded=True, tray=False)
    tray_svg = build_svg(rounded=True, tray=True)
    logo_svg = build_svg(rounded=False, tray=False)
    fg_svg = build_svg(rounded=False, tray=False, transparent_bg=True)

    with sync_playwright() as p:
        try:
            browser = p.chromium.launch(channel="msedge")
        except Exception:
            browser = p.chromium.launch()
        page = browser.new_page(viewport={"width": 2048, "height": 2048}, device_scale_factor=1)
        hi_res = render_svg(page, icon_svg)
        tray_hi_res = render_svg(page, tray_svg)
        logo_hi_res = render_svg(page, logo_svg)
        fg_hi_res = render_svg(page, fg_svg)
        browser.close()

    icon_1024 = hi_res.resize((1024, 1024), Image.Resampling.LANCZOS)
    icon_128 = hi_res.resize((128, 128), Image.Resampling.LANCZOS)
    logo_1024 = logo_hi_res.resize((1024, 1024), Image.Resampling.LANCZOS)

    out_1024 = ASSETS_DIR / "icon.png"
    out_128 = ASSETS_DIR / "icon_128.png"
    out_ico = ASSETS_DIR / "AppIcon.ico"
    out_logo = ROOT / "logo.png"

    icon_1024.save(out_1024, format="PNG", optimize=True)
    icon_128.save(out_128, format="PNG", optimize=True)
    logo_1024.save(out_logo, format="PNG", optimize=True)
    build_ico(hi_res, tray_hi_res, out_ico)
    generate_android_icons(icon_1024, logo_1024, fg_hi_res)

    print(f"Generated: {out_1024} ({out_1024.stat().st_size} bytes)")
    print(f"Generated: {out_128} ({out_128.stat().st_size} bytes)")
    print(f"Generated: {out_ico} ({out_ico.stat().st_size} bytes)")
    print(f"Generated: {out_logo} ({out_logo.stat().st_size} bytes)")


if __name__ == "__main__":
    main()
