# M404 Hi-Lo Pass Equalizer: plugin

Manual: [MANUAL.md](MANUAL.md) — the panel, every control, signal flow. Tests: [TEST.md](TEST.md).

The Ward-Beck M404 Hi-Lo Pass Equalizer (1968|1) as a **VST3 / CLAP plugin** with its M404A escutcheon, and as
the DSP the **Ward-Beck Audio Tap** can run as an insert.

**Download** the VST3 / CLAP for Windows, macOS and Linux from this repo's [releases](https://github.com/WardBeckSystems/MODULES.FILTERS.M404-Equalizer/releases/latest). All Ward-Beck plugins: [Ward-Beck Plugin Core](https://github.com/WardBeckSystems/Ward-Beck-Plugin-Core#plugins).

| Control | Positions | What it does |
|---|---|---|
| HF CUT | .5, 1, 2, 3, 4, 5, 6, 8, 10, 12 kHz, OFF | low pass, 18 dB/octave, 3 dB points |
| HI / HI&LO / LO | 3 | the HF cut alone, both, or the LF cut alone |
| LF CUT | OFF, 70, 100, 150, 250, 500 Hz, 1, 2, 3, 4, 5 kHz | high pass, 18 dB/octave, 3 dB points |
| EQUALIZER ON + lamp | in / out | the equalizer in or out (lamp lit when in) |

The hardware's 35 dB mic preamplifier is left out: the plugin runs at unity, as the equalizer section does.

```bash
cargo xtask bundle wbs-m404 --release        # target/bundled/wbs-m404.vst3 and wbs-m404.clap
cargo test --locked --no-default-features    # the DSP's tests, as the release runs them (all tests: TEST.md)
python3 tools/build_plugins.py M404          # (from WBSps.ca) build, deploy to ~/.vst3 ~/.clap, load in REAPER
```

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

**Sources.** The M404 manual (general description, technical data); outline drawing 404-04-010 (M404A, Feb 1970)
for the escutcheon.

Copyright (c) 2016 Tony Kuzub, contributor and maintainer (i@like.audio). Licensed under the Apache License, Version 2.0 (http://www.apache.org/licenses/LICENSE-2.0). Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca).
