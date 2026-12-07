#!/usr/bin/env python3
"""Build the SynthCraft v0.6.0 Studio Owner's Manual Booklet using Storytold DesignCraft CLI.

Generates:
  - docs/booklet/synthcraft-owners-manual-v0.6.0.designcraft  (native editable DesignCraft project)
  - docs/booklet/synthcraft-owners-manual-v0.6.0.pdf          (print-ready A5 PDF booklet)
  - docs/booklet/cover_preview.png                            (high-res cover thumbnail)
"""

from __future__ import annotations

import json
import re
import subprocess
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
WB_DIR = ROOT / "docs" / "workbenches"
OUT_DIR = ROOT / "docs" / "booklet"
DC_CLI = Path(r"C:\Program Files\DesignCraft\designcraft-cli.exe")

# A5 in points: 419.53 x 595.28 pt
W = 420.0
H = 595.0
M = 30.0


def clean_md(text: str) -> str:
    text = re.sub(r"\*\*([^*]+)\*\*", r"\1", text)
    text = re.sub(r"\*([^*]+)\*", r"\1", text)
    text = re.sub(r"`([^`]+)`", r"\1", text)
    text = re.sub(r"\[([^\]]+)\]\([^)]+\)", r"\1", text)
    return text.strip()


def parse_workbench_summary(md_path: Path) -> dict:
    raw = md_path.read_text(encoding="utf-8")
    lines = raw.splitlines()
    title = md_path.stem
    intro = []
    subs = []
    lineage = []
    tracks = []
    section = "intro"

    for line in lines:
        s = line.strip()
        if s.startswith("# "):
            title = s[2:].strip()
            continue
        if s.startswith("## Subpage "):
            subs.append(clean_md(s[3:]))
            section = "sub"
            continue
        if s.startswith("### "):
            hdr = s[4:].lower()
            if "provenance" in hdr or "lineage" in hdr:
                section = "lineage"
            elif "famous tracks" in hdr:
                section = "tracks"
            elif "what it does" in hdr:
                section = "what"
            else:
                section = "other"
            continue
        if not s or s == "---" or s.startswith("```"):
            continue
        if section == "intro" and len(intro) < 2:
            intro.append(clean_md(s))
        elif section == "lineage" and s.startswith("- ") and len(lineage) < 3:
            lineage.append(clean_md(s))
        elif section == "tracks" and s.startswith("- ") and len(tracks) < 3:
            tracks.append(clean_md(s))

    return {
        "title": title,
        "intro": " ".join(intro)[:360],
        "subs": subs,
        "lineage": lineage,
        "tracks": tracks,
    }


def add_rect(steps: list, spread: int, rect: list[float], swatch: str) -> None:
    steps.append({"command": "frame.create", "params": {"spread": spread, "rect": rect, "content": "unassigned"}})
    steps.append({"command": "object.fill", "params": {"swatch": swatch}})


def add_text(steps: list, spread: int, rect: list[float], text: str, style_name: str) -> None:
    steps.append({
        "command": "frame.create",
        "params": {"spread": spread, "rect": rect, "content": "text", "text": text, "caret": True},
    })
    steps.append({"command": "edit.selectAll", "params": {}})
    steps.append({"command": "style.paragraph.apply", "params": {"name": style_name, "clearOverrides": True}})


def add_image(steps: list, spread: int, rect: list[float], img_path: Path) -> None:
    if not img_path.exists():
        return
    steps.append({"command": "place.load", "params": {"path": str(img_path), "embed": True}})
    steps.append({"command": "place.drop", "params": {"spread": spread, "x": rect[0], "y": rect[1], "rect": rect}})


def build_script() -> list[dict]:
    wb_files = sorted(WB_DIR.glob("*.md"))
    workbenches = [parse_workbench_summary(p) for p in wb_files]
    total_pages = 3 + len(workbenches) + 4  # Cover + TOC + Gallery + 15 WBs + Lineage + CLI + Cost + Back = 22

    steps: list[dict] = [
        {
            "command": "file.new",
            "params": {
                "intent": "print",
                "units": "points",
                "width": W,
                "height": H,
                "pages": total_pages,
                "facingPages": False,
                "margins": M,
                "title": "SynthCraft v0.6.0 Studio Owner's Manual",
            },
        },
        # Studio Hardware Palette Swatches
        {"command": "swatch.create", "params": {"name": "Obsidian", "color": "#101622"}},
        {"command": "swatch.create", "params": {"name": "WarmAmber", "color": "#F59E0B"}},
        {"command": "swatch.create", "params": {"name": "CoverCream", "color": "#F1F5F9"}},
        {"command": "swatch.create", "params": {"name": "StudioCyan", "color": "#0369A1"}},
        {"command": "swatch.create", "params": {"name": "SoftCream", "color": "#F5F2EA"}},
        {"command": "swatch.create", "params": {"name": "TintCyan", "color": "#EBF5FB"}},
        {"command": "swatch.create", "params": {"name": "InkDark", "color": "#141A26"}},
        {"command": "swatch.create", "params": {"name": "MutedSlate", "color": "#4B5563"}},
        # Paragraph Styles
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "CoverTitle",
                "chars": {"fontFamily": "Segoe UI", "fontStyle": "Bold", "size": 26, "leading": {"kind": "points", "value": 30}, "fill": "[Paper]"},
            },
        },
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "CoverSub",
                "chars": {"fontFamily": "Segoe UI", "size": 10.5, "leading": {"kind": "points", "value": 15}, "fill": "CoverCream"},
            },
        },
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "PageHeader",
                "chars": {"fontFamily": "Segoe UI", "fontStyle": "Bold", "size": 13.5, "leading": {"kind": "points", "value": 17}, "fill": "[Paper]"},
            },
        },
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "SectionHead",
                "chars": {"fontFamily": "Segoe UI", "fontStyle": "Bold", "size": 10.5, "leading": {"kind": "points", "value": 14}, "fill": "StudioCyan"},
            },
        },
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "BodyText",
                "chars": {"fontFamily": "Segoe UI", "size": 8.8, "leading": {"kind": "points", "value": 12.6}, "fill": "InkDark"},
            },
        },
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "CalloutText",
                "chars": {"fontFamily": "Segoe UI", "size": 8.0, "leading": {"kind": "points", "value": 11.4}, "fill": "InkDark"},
            },
        },
        {
            "command": "style.paragraph.create",
            "params": {
                "name": "FooterText",
                "chars": {"fontFamily": "Segoe UI", "size": 7.5, "leading": {"kind": "points", "value": 10}, "fill": "MutedSlate"},
            },
        },
    ]

    # ---- Page 1 (spread 0): Cover ----
    add_rect(steps, 0, [0, 0, W, 195], "Obsidian")
    add_rect(steps, 0, [0, 195, W, 201], "WarmAmber")
    add_text(steps, 0, [M, 34, W - M, 108], "SYNTHCRAFT v0.6.0\nSTUDIO OWNER'S MANUAL", "CoverTitle")
    add_text(
        steps,
        0,
        [M, 118, W - M, 182],
        "Pure-Rust Modular Synthesizer, Cathedral Pipe Organ Console, 64-Step Acid Sequencer, TR-808/909 Drums, 6-Op FM, Granular/Spectral, Neural DDSP, CLAP 1.2.2, VCV Rack 2 & 72 MCP Tools",
        "CoverSub",
    )
    add_image(steps, 0, [M, 218, W - M, 488], ROOT / "docs" / "assets" / "synthcraft_genesis_comic.jpg")
    add_text(
        steps,
        0,
        [M, 508, W - M, 565],
        "15 Workbenches  |  39 Subpages  |  129 Audio-Verified Presets\nSandra Schipal (Vienna)  |  github.com/sandraschi/synthcraft  |  Laid out with Storytold DesignCraft",
        "FooterText",
    )

    # ---- Page 2 (spread 1): Table of Contents ----
    add_rect(steps, 1, [0, 0, W, 54], "Obsidian")
    add_rect(steps, 1, [0, 54, W, 58], "WarmAmber")
    add_text(steps, 1, [M, 16, W - M, 46], "CONTENTS & STUDIO OVERVIEW", "PageHeader")
    toc_lines = [
        "1. Cover -- The Genesis of SynthCraft",
        "2. Contents & Five Ways to Run SynthCraft",
        "3. Desktop Studio Visual Tour (4 Screenshots)",
    ]
    for idx, wb in enumerate(workbenches, start=4):
        toc_lines.append(f"{idx}. {wb['title']}")
    toc_lines.extend([
        f"{4 + len(workbenches)}. Synth Lineage & Famous Tracks Hall of Fame",
        f"{5 + len(workbenches)}. CLI & 72 MCP 2026-07-28 Tools Quick Reference",
        f"{6 + len(workbenches)}. Building SynthCraft By Hand (2024 Cost Estimate)",
        f"{7 + len(workbenches)}. Back Cover -- Quick Start & Releases",
    ])
    add_text(steps, 1, [M, 74, W - M, 390], "\n".join(toc_lines), "BodyText")
    add_rect(steps, 1, [M, 405, W - M, 540], "SoftCream")
    add_text(
        steps,
        1,
        [M + 10, 415, W - M - 10, 532],
        "FIVE WAYS TO RUN SYNTHCRAFT\n"
        "- Standalone Desktop Studio (synthcraft-app, 15 workbenches / 39 subpages)\n"
        "- Native CLAP 1.2.2 DAW Plugin (SynthCraft.clap in SoundCraft & REAPER)\n"
        "- Native VCV Rack 2 Module (SynthCraft 2.0.0) + Live HTTP Bridge\n"
        "- Live DJCraft Bridge (DJLink / DJPD / DJFX) + 48 kHz WAV Stem Forge\n"
        "- 72-Tool CLI & Sandboxed MCP 2026-07-28 Server + SEP-1865 Dashboard",
        "CalloutText",
    )
    add_text(steps, 1, [M, 560, W - M, 580], "SynthCraft v0.6.0 Owner's Manual  |  Page 2", "FooterText")

    # ---- Page 3 (spread 2): Desktop Screenshot Gallery ----
    add_rect(steps, 2, [0, 0, W, 54], "Obsidian")
    add_rect(steps, 2, [0, 54, W, 58], "WarmAmber")
    add_text(steps, 2, [M, 16, W - M, 46], "DESKTOP STUDIO VISUAL TOUR", "PageHeader")
    shots = [
        ("01_eurorack_studio.png", "Workbench 1: 3U Eurorack & Analog Studio", [M, 76, 202, 246], [M, 250, 202, 272]),
        ("02_sequencer_drums.png", "Workbench 5: 64-Step Acid & TR-808/909", [218, 76, W - M, 246], [218, 250, W - M, 272]),
        ("03_pipe_organ.png", "Workbench 15: 16-Stop Cathedral Pipe Organ", [M, 294, 202, 464], [M, 468, 202, 490]),
        ("04_daylight_nextgen.png", "Workbench 11: Daylight AAA Next-Gen Lab", [218, 294, W - M, 464], [218, 468, W - M, 490]),
    ]
    for fname, cap, irect, crect in shots:
        add_image(steps, 2, irect, ROOT / "docs" / "screenshots" / fname)
        add_text(steps, 2, crect, cap, "FooterText")
    add_text(steps, 2, [M, 560, W - M, 580], "SynthCraft v0.6.0 Owner's Manual  |  Page 3", "FooterText")

    # ---- Pages 4..18 (spreads 3..17): One Dedicated Page per Workbench (with inline UI screenshots) ----
    inline_shots = {
        0: ("01_eurorack_studio.png", "Workbench 1: 3U Eurorack Skiff, Patch Cables & Analog Voice"),
        4: ("02_sequencer_drums.png", "Workbench 5: 64-Step Acid Sequencer & TR-808/909 Drum Machine"),
        10: ("04_daylight_nextgen.png", "Workbench 11: Next-Gen Lab (MSEG, Dual Filter B, Granular & Genopatch)"),
        14: ("03_pipe_organ.png", "Workbench 15: 16-Stop Cathedral Pipe Organ Console & Bach MIDI Depot"),
    }
    for idx, wb in enumerate(workbenches):
        sp = 3 + idx
        page_num = sp + 1
        add_rect(steps, sp, [0, 0, W, 54], "Obsidian")
        add_rect(steps, sp, [0, 54, W, 58], "WarmAmber")
        add_text(steps, sp, [M, 14, W - M, 48], wb["title"].upper(), "PageHeader")

        sub_block = "INCLUDED SUBPAGES\n" + "\n".join(f"- {s}" for s in wb["subs"])
        if idx in inline_shots:
            shot_file, shot_cap = inline_shots[idx]
            add_image(steps, sp, [M, 66, W - M, 232], ROOT / "docs" / "screenshots" / shot_file)
            add_text(steps, sp, [M, 235, W - M, 249], shot_cap, "FooterText")
            add_text(steps, sp, [M, 253, W - M, 355], f"{wb['intro'][:210]}\n{sub_block}", "BodyText")
            add_rect(steps, sp, [M, 362, W - M, 452], "TintCyan")
            lin_txt = "HARDWARE LINEAGE & PROVENANCE\n" + (
                "\n".join(wb["lineage"][:2]) if wb["lineage"] else "- Pure-Rust studio architecture."
            )
            add_text(steps, sp, [M + 10, 368, W - M - 10, 448], lin_txt[:340], "CalloutText")
            add_rect(steps, sp, [M, 460, W - M, 546], "SoftCream")
            trk_txt = "FAMOUS TRACKS & ICONIC USAGE\n" + (
                "\n".join(wb["tracks"][:2]) if wb["tracks"] else "- Classic & modern electronic productions."
            )
            add_text(steps, sp, [M + 10, 466, W - M - 10, 542], trk_txt[:340], "CalloutText")
        else:
            body_text = f"{wb['intro']}\n\n{sub_block}"
            add_text(steps, sp, [M, 72, W - M, 286], body_text, "BodyText")
            add_rect(steps, sp, [M, 298, W - M, 418], "TintCyan")
            lin_txt = "HARDWARE LINEAGE & PROVENANCE\n" + (
                "\n".join(wb["lineage"]) if wb["lineage"] else "- Pure-Rust studio architecture."
            )
            add_text(steps, sp, [M + 10, 306, W - M - 10, 412], lin_txt[:560], "CalloutText")
            add_rect(steps, sp, [M, 430, W - M, 544], "SoftCream")
            trk_txt = "FAMOUS TRACKS & ICONIC USAGE\n" + (
                "\n".join(wb["tracks"]) if wb["tracks"] else "- Classic & modern electronic productions."
            )
            add_text(steps, sp, [M + 10, 438, W - M - 10, 538], trk_txt[:540], "CalloutText")

        add_text(steps, sp, [M, 560, W - M, 580], f"SynthCraft v0.6.0 Owner's Manual  |  Page {page_num}", "FooterText")

    # ---- Page 19 (spread 18): Synth Lineage Hall of Fame ----
    sp_lin = 3 + len(workbenches)
    add_rect(steps, sp_lin, [0, 0, W, 54], "Obsidian")
    add_rect(steps, sp_lin, [0, 54, W, 58], "WarmAmber")
    add_text(steps, sp_lin, [M, 16, W - M, 46], "SYNTH LINEAGE & FAMOUS TRACKS", "PageHeader")
    hall_text = (
        "- Moog Minimoog & Doepfer A-100: Donna Summer 'I Feel Love' (1977), Kraftwerk 'Autobahn'\n"
        "- Don Buchla 259 & 292 LPG: Morton Subotnick 'Silver Apples of the Moon' (1967)\n"
        "- Roland TB-303 Acid: Phuture 'Acid Tracks' (1987), Daft Punk 'Da Funk' (1995)\n"
        "- Roland TR-808 & TR-909: Marvin Gaye 'Sexual Healing', Jeff Mills 'The Bells'\n"
        "- Korg M1 PCM (1988): Robin S. 'Show Me Love' (Organ 2), Madonna 'Vogue' (Piano)\n"
        "- Yamaha DX7 & JP-8000: A-ha 'Take On Me' (1985), Darude 'Sandstorm' (1999)\n"
        "- Korg MS-20 & Serum MSEG: Chemical Brothers 'Block Rockin' Beats', Skrillex\n"
        "- Brian Eno Shimmer & Boards Tape: U2 'The Unforgettable Fire', Boards of Canada\n"
        "- Yamaha CS-80 & MPE / DDSP: Vangelis 'Blade Runner Blues' (1982), Magenta DDSP\n"
        "- Sennheiser VSM-201 & Juno Chords: Kraftwerk 'The Robots', Daft Punk, Basic Channel\n"
        "- Silbermann & Cavaille-Coll Pipe Organs: J.S. Bach BWV 565, Widor, Zimmer 'Interstellar'"
    )
    add_text(steps, sp_lin, [M, 74, W - M, 540], hall_text, "BodyText")
    add_text(steps, sp_lin, [M, 560, W - M, 580], f"SynthCraft v0.6.0 Owner's Manual  |  Page {sp_lin + 1}", "FooterText")

    # ---- Page 20 (spread 19): CLI & 72 MCP Tools ----
    sp_cli = sp_lin + 1
    add_rect(steps, sp_cli, [0, 0, W, 54], "Obsidian")
    add_rect(steps, sp_cli, [0, 54, W, 58], "WarmAmber")
    add_text(steps, sp_cli, [M, 16, W - M, 46], "CLI & 72 MCP 2026-07-28 TOOLS", "PageHeader")
    cli_text = (
        "All 72 MCP tools and CLI subcommands invoke L1 synthcraft_core::Command::dispatch.\n\n"
        "SANDBOXED MCP LAUNCH:\n"
        "synthcraft-mcp --automation-read-root D:\\AudioIn --automation-write-root D:\\AudioOut mcp\n\n"
        "TOOL FAMILIES (72 TOTAL):\n"
        "- Core & Presets: synth_status, list_patches (129), load_patch, set_patch_param (incl. vintage_slop, bass_comp), synthcraft_dashboard (SEP-1865)\n"
        "- Oscillators, Filter & Mod: update_oscillators, update_filter, update_envelope_lfo, set_mod_route, set_arpeggiator, set_tuning\n"
        "- Sequencer & Drums: set_sequencer_length (16..64), set_sequencer_step, load_drum_preset, import_midi_file\n"
        "- 3U Rack & CLAP Host: add_rack_module, connect_rack_cable, load_rack_preset, scan_clap_plugins, configure_clap_host\n"
        "- Next-Gen & Pro Lab: set_mseg_filter2, set_granular_spectral, run_genopatch, set_fm6_unison, set_studio_fx, set_physical_wdf, set_ddsp_timbre, set_perf_master\n"
        "- Hardware & Live Bridges: Pocket 6-Op FM companion librarian (5 tools), Live VCV Rack 2 HTTP Bridge (6 tools), DJCraft Stem Forge, WASM AudioWorklet export"
    )
    add_text(steps, sp_cli, [M, 74, W - M, 540], cli_text, "BodyText")
    add_text(steps, sp_cli, [M, 560, W - M, 580], f"SynthCraft v0.6.0 Owner's Manual  |  Page {sp_cli + 1}", "FooterText")

    # ---- Page 21 (spread 20): By-Hand 2024 Post-Mortem ----
    sp_cost = sp_cli + 1
    add_rect(steps, sp_cost, [0, 0, W, 54], "Obsidian")
    add_rect(steps, sp_cost, [0, 54, W, 58], "WarmAmber")
    add_text(steps, sp_cost, [M, 16, W - M, 46], "BUILDING THIS BY HAND (2024 BILL)", "PageHeader")
    cost_text = (
        "\"We just wanted a simple softsynth. One oscillator and a filter.\"\n\n"
        "MEASURED INVENTORY (2026-12-07, v0.6.0):\n"
        "- First-party Pure Rust: 36,690+ lines across 79 files / 7 workspace crates\n"
        "- VCV Rack 2 C++ module: 441 lines (native Rack SDK 2.6.6)\n"
        "- Documentation stack: 35+ Markdown sub-READMEs + 115 KB HTML handbook\n"
        "- Cargo dependency graph: 523 crates resolved in Cargo.lock\n"
        "- Automated verification: 121+ tests, 0 clippy warnings (-D warnings)\n\n"
        "REALISTIC 2024 ESTIMATE (3 DOMAIN-COMPETENT SENIOR ENGINEERS):\n"
        "- Calendar time: 10 to 16 months (2.5 to 4.0 person-years)\n"
        "- Vienna / Berlin engineering payroll: EUR 350,000 -- EUR 500,000\n"
        "- Where months vanish: WDF/FDTD math prototyping, Win32/wgpu CLAP GUI embedding, MinGW VCV Rack 2 cross-linking, 129 presets, 39 accessible subpages, and 20 rounds of audio debugging.\n\n"
        "Still want to type it all by hand? Better put the kettle on."
    )
    add_text(steps, sp_cost, [M, 74, W - M, 540], cost_text, "BodyText")
    add_text(steps, sp_cost, [M, 560, W - M, 580], f"SynthCraft v0.6.0 Owner's Manual  |  Page {sp_cost + 1}", "FooterText")

    # ---- Page 22 (spread 21): Back Cover ----
    sp_back = sp_cost + 1
    add_rect(steps, sp_back, [0, 0, W, H], "Obsidian")
    add_rect(steps, sp_back, [0, 0, W, 8], "WarmAmber")
    add_rect(steps, sp_back, [0, H - 8, W, H], "WarmAmber")
    add_text(steps, sp_back, [M, 120, W - M, 200], "SYNTHCRAFT v0.6.0", "CoverTitle")
    add_text(
        steps,
        sp_back,
        [M, 210, W - M, 430],
        "Pure-Rust Modular Synthesizer Studio\n"
        "15 Workbenches  ·  39 Subpages  ·  129 Presets  ·  72 MCP Tools\n\n"
        "QUICK START:\n"
        "  .\\start.ps1\n"
        "  just clap-install\n"
        "  Start-Process docs\\site\\index.html\n\n"
        "RELEASES & SOURCE:\n"
        "  https://github.com/sandraschi/synthcraft\n"
        "  Dual-licensed under MIT OR Apache-2.0\n\n"
        "Typeset natively with Storytold DesignCraft.",
        "CoverSub",
    )

    return steps


def main() -> None:
    if not DC_CLI.exists():
        raise SystemExit(f"Storytold DesignCraft CLI not found at {DC_CLI}")
    OUT_DIR.mkdir(parents=True, exist_ok=True)
    steps = build_script()
    out_dc = OUT_DIR / "synthcraft-owners-manual-v0.6.0.designcraft"
    out_pdf = OUT_DIR / "synthcraft-owners-manual-v0.6.0.pdf"
    out_thumb = OUT_DIR / "cover_preview.png"

    with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8") as tf:
        json.dump(steps, tf, indent=2)
        script_path = Path(tf.name)

    try:
        cmd = [
            str(DC_CLI),
            "script",
            str(script_path),
            "--save",
            str(out_dc),
            "--export",
            str(out_pdf),
        ]
        res = subprocess.run(cmd, capture_output=True, text=True)
        if res.returncode != 0:
            print("STDOUT:", res.stdout)
            print("STDERR:", res.stderr)
            raise SystemExit(res.returncode)
        print(res.stdout.strip())
    finally:
        script_path.unlink(missing_ok=True)

    # Render cover thumbnail & validate PDF
    subprocess.run([str(DC_CLI), "thumbnail", str(out_dc), str(out_thumb), "1200"], check=True)
    val = subprocess.run([str(DC_CLI), "validate-pdf", str(out_pdf)], capture_output=True, text=True)
    print("validate-pdf:", val.stdout.strip(), val.stderr.strip())
    print(f"Built {out_dc} ({out_dc.stat().st_size:,} B) + {out_pdf} ({out_pdf.stat().st_size:,} B)")


if __name__ == "__main__":
    main()
