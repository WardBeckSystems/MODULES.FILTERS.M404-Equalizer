# M404 Hi-Lo Pass Equalizer — plugin manual

The Ward-Beck M404 (1968|1) is a hi-lo pass equalizer module: a high-frequency cut (low pass) and a low-frequency
cut (high pass), ten cut-off frequencies each plus OFF, 18 dB/octave, calibrated at the 3 dB point, with a selector
for the HI cut, the LO cut or both, and an in / out switch. The hardware also had a low-noise preamplifier (35 dB
gain in its description). The plugin is the equalizer section as a VST3 / CLAP plugin and a standalone program, at
unity gain, with the module's escutcheon as its window.

## Install

Free. No key, no account, no activation.

| | VST3 | CLAP |
|---|---|---|
| Linux | `~/.vst3/wbs-m404.vst3` | `~/.clap/wbs-m404.clap` |
| Windows | `C:\Program Files\Common Files\VST3\` | `C:\Program Files\Common Files\CLAP\` |
| macOS | `/Library/Audio/Plug-Ins/VST3/` or `~/Library/Audio/Plug-Ins/VST3/` | `/Library/Audio/Plug-Ins/CLAP/` or `~/Library/Audio/Plug-Ins/CLAP/` |

Download the bundles from the repo's releases, copy them into the folder, then rescan plug-ins in the host. The
host lists it as **WBS M404 Hi-Lo Pass Equalizer** (vendor Ward-Beck Systems).

Standalone, no host needed:

```bash
wbs-m404-standalone                      # JACK if it is running, else no audio (dummy)
wbs-m404-standalone --backend alsa       # Linux without JACK (also: coreaudio on macOS, wasapi on Windows)
wbs-m404-standalone --backend dummy      # the panel only, no audio device
wbs-m404-standalone --help               # sample rate, period size, devices, JACK connections
```

Build from source (in this folder):

```bash
cargo xtask bundle wbs-m404 --release                               # target/bundled/wbs-m404.vst3 and .clap
cargo run --release --features standalone --bin wbs-m404-standalone
```

## The panel

![The M404 panel at its default settings, controls numbered](manual/panel.png)

The panel stands upright as in the console: WBS at the top, HF CUT, the selector, LF CUT, then EQUALIZER ON at the
foot. The WBS logo bottom right opens ward-beck.ca. The badge reads **M404A**: the window is the M404A escutcheon,
outline drawing 404-04-010 (Feb 1970|3), the front plate of the M404. The sound is the M404's.

## Controls

| # | Control | Range | Default | What it does |
|---|---|---|---|---|
| 1 | HF CUT (kHz) | .5, 1, 2, 3, 4, 5, 6, 8, 10, 12 kHz, OFF | OFF | Low pass, 18 dB/octave, −3 dB at the mark. Takes off hiss, edge and top end; 8 to 12 kHz for a gentle clean-up, 3 kHz and under for a telephone or radio sound. |
| 2 | HI / LO | HI, HI&LO, LO | HI&LO | Which cut is in: HI = HF CUT alone, LO = LF CUT alone, HI&LO = both. The other knob then does nothing. |
| 3 | LF CUT (Hz × 100) | OFF, .7, 1, 1.5, 2.5, 5, 10, 20, 30, 40, 50 (70 Hz … 5 kHz) | OFF | High pass, 18 dB/octave, −3 dB at the mark. 70 to 150 Hz for rumble and wind; higher for thin, small sounds. |
| 4 | EQUALIZER ON lamp (amber) | on / off | on | Lit while EQUALIZER ON is in, whatever the cut knobs are set to. |
| 5 | EQUALIZER ON | in / out | in | Switches both cuts in or out. Out = straight through, for an instant before / after. |

## Signal flow

```mermaid
flowchart LR
  IN[Input] --> ON{EQUALIZER ON}
  ON -- out --> OUT[Output]
  ON -- in --> LF[LF CUT high pass 18 dB/oct]
  LF --> HF[HF CUT low pass 18 dB/oct]
  HF --> OUT
  SEL{{HI / LO}} -.HI skips.-> LF
  SEL -.LO skips.-> HF
```

A cut at OFF, or skipped by the selector, passes the signal untouched. Each cut is a 6 dB/octave section and a
12 dB/octave section in series, as on the schematic.

## Operating tips

- Knobs: drag up or down to turn; hold Shift for fine travel; the scroll wheel moves a switch one position per
  notch; double-click returns it to its default.
- The push-button latches: click to toggle; pressed in = on, the cap sits lower and darker.
- HI / LO is the quick way to compare one cut against both, without losing either knob's setting.
- Both cuts in make a band pass: LF CUT 2.5 (250 Hz) with HF CUT 3 kHz is a telephone voice.
- LF CUT at 5 (500 Hz) and above and HF CUT at 5 kHz and under can overlap: set HF CUT above LF CUT or the signal
  all but disappears.

## In the Ward-Beck Audio Tap

The same DSP (this crate with `default-features = false`) runs as the **M404** insert in Ward-Beck-Plugin-Core
`inserts`: the Audio Tap's `/api/inserts` chains and `/api/racks`, and the XTM's FILTERS rack. Its settings are
`eq_on`, `mode` (`hi`, `both`, `lo`), `hf` and `lf` (0 … 10); the Hz of each position is reported read only. In
the XTM the M404 stands in the second FILTERS rack (four, each beside an M462A) and the third (four, each beside an
M402B). The insert filters the first eight channels of a stream; more channels pass through.

## Check-in with the Audio Tap

While an instance is loaded in a DAW (Digital Audio Workstation), it tells a Ward-Beck Audio Tap on the same computer
that it is there: every 30 seconds it sends its model, name, format (VST3, CLAP or standalone), version and the name of
the host program to `http://127.0.0.1:8467/api/daw`. The XTM's M5212 DOWNLOADS module then lists it. Nothing leaves the
computer, no audio is sent, and with no Tap running nothing happens.

## Specifications

| | |
|---|---|
| Formats | VST3, CLAP, standalone (Linux, Windows, macOS) |
| Channels | stereo 2 in / 2 out (default), mono 1 in / 1 out; each channel processed alike |
| Sample rates | any the host runs; corners pre-warped so each mark is −3 dB at any rate, clamped below 0.45 × the rate |
| Latency | 0 samples |
| Gain | unity (the hardware preamplifier is left out) |
| Filters | 3rd-order Butterworth, 18 dB/octave |
| Parameters | 4: EQUALIZER ON, HI / LO, HF CUT, LF CUT (all stepped) |
| Window | 214 × 860 px |
| Version | 26.12.30 |
| IDs | CLAP `ca.ward-beck.m404`; VST3 class `WBS-M404-HiLoEq1` |

## Troubleshooting

- **The host does not list it.** Check the bundle is in the VST3 or CLAP folder above itself, then rescan.
- **A knob does nothing.** The selector skips it (HI skips LF CUT, LO skips HF CUT), or it is at OFF, or
  EQUALIZER ON is out.
- **The lamp is lit but nothing changes.** The lamp shows EQUALIZER ON only; at default both cuts are at OFF.
- **Little or no sound.** Both cuts in and overlapping (LF CUT higher than HF CUT). Open one of them.
- **Standalone runs but is silent.** With no JACK server the default backend falls back to dummy (no audio). Start
  JACK, or run with `--backend alsa` (Linux), `coreaudio` (macOS) or `wasapi` (Windows), and pick devices with
  `--input-device` / `--output-device`.

Anthony Peter Kuzub — Ward-Beck Systems is a trademark (Ward-Beck.com - Ward-Beck.ca). Licensed under the Apache License 2.0; maintainer: i@like.audio
