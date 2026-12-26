# Sp9ceVerb

**A reverb plugin with nine spaces on one engine, by OpenGrid.** Room, Hall,
Plate, Chamber, Concert Hall, Random Hall, Vintage Plate, Ambience and Chaos
share one signal path, and the editor shows the reverb as it works.

![Sp9ceVerb, Hall with the decay surface](docs/images/sp9ceverb-hall-surface.png)

| Ocean view (Concert Hall) | Orbit view (Plate) |
|---|---|
| ![Ocean view](docs/images/sp9ceverb-concert-ocean.png) | ![Orbit view](docs/images/sp9ceverb-plate-orbit.png) |

| Chaos | Preset browser |
|---|---|
| ![Chaos](docs/images/sp9ceverb-chaos.png) | ![Preset browser](docs/images/sp9ceverb-presets.png) |

*The pictures are rendered from the plugin's own editor code by `sp9ceverb-preview`.*

## Version 1.1.1-Beta

A naming release. Four common controls have clearer names in the host and the
editor: Reverb Time is **Verb Tail**, Bass X-Over is **Bass Freq**, Bass RT is
**Bass Decay**, and HF Damping is **Rolloff**. Ranges, defaults and behaviour
are unchanged, and presets and sessions keep their values.

- Nine spaces, each with its own controls below ten shared ones.
- Three displays of the same signal: a 3D decay surface, an ocean of waves and
  an orbit view, with a stereo output meter.
- 38 factory presets, chosen from the preset bar or the browser.
- CLAP, VST3, Audio Unit, LV2 and AAX on macOS (universal binaries for Apple
  silicon and Intel Macs), plus CLAP, VST3 and LV2 on Windows x64 and Linux
  x86_64.
- The tail length is reported to the host, so exports keep the ring-out
  (CLAP, VST3 and Audio Unit).
- Chaos: in-loop nonlinearity, governed self-oscillation, pitch drift and
  scramble. Its output stays at or below -0.5 dBFS and is repeatable.

## Download

**macOS 11 or later, Apple silicon and Intel:**
[Sp9ceVerb-1.1.1-Beta-macos.pkg](https://github.com/MistaMin/Sp9ceVerb/releases/download/v1.1.1-Beta/Sp9ceVerb-1.1.1-Beta-macos.pkg) ·
[Sp9ceVerb-1.1.1-Beta-macos.dmg](https://github.com/MistaMin/Sp9ceVerb/releases/download/v1.1.1-Beta/Sp9ceVerb-1.1.1-Beta-macos.dmg) ·
[User manual (PDF)](https://github.com/MistaMin/Sp9ceVerb/releases/download/v1.1.1-Beta/Sp9ceVerb-User-Manual.pdf)

The installer offers **CLAP, VST3, Audio Unit, LV2 and AAX**, one choice per
format.
It is signed with Developer ID and notarized by Apple, and the AAX is signed
with PACE Eden for Pro Tools. The disk image holds the same installer with the
manual and the licence texts. Checksums are on the
[release page](https://github.com/MistaMin/Sp9ceVerb/releases/tag/v1.1.1-Beta).

**Windows 10 or later, x64:**
[Sp9ceVerb-1.1.1-Beta-windows-x64-setup.exe](https://github.com/MistaMin/Sp9ceVerb/releases/download/v1.1.1-Beta/Sp9ceVerb-1.1.1-Beta-windows-x64-setup.exe)

**Linux x86_64:**
[Sp9ceVerb-1.1.1-Beta-linux-x86_64.tar.gz](https://github.com/MistaMin/Sp9ceVerb/releases/download/v1.1.1-Beta/Sp9ceVerb-1.1.1-Beta-linux-x86_64.tar.gz)

The Windows installer offers **CLAP, VST3 and LV2** (installed under
`Common Files\CLAP`, `Common Files\VST3` and `Common Files\LV2`) and is
**unsigned** in this beta, so Windows SmartScreen will warn before running it.
The Linux archive contains `usr/lib/clap`, `usr/lib/vst3`, `usr/lib/lv2` and
the licence texts; unpack to `/` for a system install or copy the bundles into
`~/.clap`, `~/.vst3` and `~/.lv2`.

This is a beta. There is no standalone application and no Windows AAX in this
release. The Windows and Linux builds pass unit tests and format validators,
but have not yet been tested in DAW hosts. On macOS, the AAX passes Avid's
validator; 1.0.1-Beta was tested in Pro Tools 2025.10, and 1.1.1-Beta has not
been tested in Pro Tools yet.

## User guide

See the [user manual](docs/USER_MANUAL.md): every control with its range and
default, the displays, the presets and the host notes. Changes are in the
[changelog](CHANGELOG.md) and the [release notes](RELEASE_NOTES.md).

## The spaces

| Space | Character |
|---|---|
| Room | early-reflection patterns, optional reverse, separate early and tail predelay |
| Hall | four adjustable early reflections, slow modulation, tap slope |
| Plate, Chamber | a plate-style tail with left and right echoes and an Infinite hold |
| Concert Hall | a hall with a selectable chorus and a Definition control |
| Random Hall | a hall with stronger modulation |
| Vintage Plate | a plate with one discrete reflection per side, echoes and Infinite |
| Ambience | short, dense and unobtrusive: a front softener, a small room and a quiet plateau |
| Chaos | deliberately unstable, and still bounded |

The design is original. Where it came from is stated in
[docs/PROVENANCE.md](docs/PROVENANCE.md), and where the preset values came from
in [presets/README.md](presets/README.md).

## Build from source

macOS (universal arm64 and x86_64):

```sh
cargo test --workspace --release      # engine tests, no SDK needed
scripts/build.sh                      # CLAP and LV2 into dist/
scripts/build.sh --install            # also copy them to ~/Library/Audio/Plug-Ins
scripts/build_shells.sh               # VST3, Audio Unit and AAX into dist/
```

Windows x64 (PowerShell, Visual Studio C++ Build Tools):

```powershell
cargo test --workspace --release
cd plugin; ..\scripts\cargo_sdk.ps1 test --release
.\scripts\build_windows.ps1           # CLAP, LV2 and VST3 into dist\windows
.\scripts\build_windows.ps1 -Install  # also copy into user plug-in folders
```

Linux x86_64:

```sh
cargo test --workspace --release
cd plugin && ../scripts/cargo_sdk test --release
scripts/build_linux.sh                # CLAP, LV2 and VST3 into dist/linux
scripts/build_linux.sh --install      # also copy into ~/.clap, ~/.lv2 and ~/.vst3
```

Rust is required. OpenPluginSDK (1.0.0-beta.2, with GoodLookinDri in its tree) is
found at build time (a `Dependencies` folder next to or above this one, or the
`OPENPLUGIN_SDK` variable). Building VST3 also needs the VST3 SDK (`VST3_SDK`);
on macOS `scripts/build_shells.sh` also needs the AudioUnitSDK and, for AAX,
the Avid AAX SDK. Pro Tools only loads an AAX that is signed
(`scripts/sign_aax.sh`). macOS builds are universal and need the Rust targets
`aarch64-apple-darwin` and `x86_64-apple-darwin`; `SP9CE_ARCHS=arm64` builds
one architecture.

How the repository is laid out:

- `crates/engine` (`sp9ce-engine`): the DSP. No dependencies and no allocation
  on the audio path. One signal path, nine voicings.
- `plugin` (`sp9ceverb`): the plugin on OpenPluginSDK, the GoodLookinDri
  editor, the CLAP entry, the LV2 and the C interface the VST3, Audio Unit
  and AAX shells link.
- `presets/`: the factory presets as text files, one folder per space. They
  are built into the plugin.
- `tools/`: the measurement runner, the level calibration, the editor checks
  and `build_user_manual.py`, which builds the PDF manual.

## License

Sp9ceVerb source code is [MIT licensed](LICENSE); copyright (c) 2026 Marcos
Quirino Deida. The official binaries are distributed as **freeware**, free of
charge for personal or commercial audio production. See the
[official binary terms](BINARY_LICENSE.txt) and the
[third-party licences](THIRD_PARTY_LICENSES.md).

The AAX links the Avid AAX SDK, which is not covered by the MIT licence and is
not in this repository. VST is a trademark of Steinberg Media Technologies
GmbH. Audio Units is a trademark of Apple Inc. AAX and Pro Tools are
trademarks of Avid Technology, Inc.
