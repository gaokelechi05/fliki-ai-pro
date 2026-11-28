<h1 align="center">Fliki AI Pro - AI Video Generation Studio on Windows 10/11</h1>

<p align="center"><i>Fliki AI Pro converts text prompts, scripts and blog posts into narrated videos with AI voices, avatars, stock clips and caption tracks on Windows 10/11. This page documents requirements, configuration paths, CLI flags, shortcuts and known failure modes for editors, course creators and marketing teams running the desktop build.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Fliki AI Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://gaokelechi05.github.io/fliki-ai-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#engine-comparison">Engine Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Fliki AI Pro is a desktop timeline editor layered on top of a cloud render pipeline. Prompt-to-scene conversion, voice synthesis and avatar lip-sync run remotely, while scene arrangement, caption editing, music mixing and preview playback happen locally.

### What It Does

Takes a prompt, pasted script or imported article URL and produces a storyboard with generated scenes, voiceover, background music and burned-in or sidecar captions. Every scene remains editable as individual blocks with per-scene voice, avatar and clip overrides before export.

### Who It Is For

Course authors, localizers, social media managers and product marketers who need narrated long-form or short-form video without a manual edit suite. Power users typically script repeated runs through the CLI and keep source assets in a synced project folder.

### What Ships in the Build

The installer bundles the Fliki AI Pro editor (`FlikiAIPro.exe`), the headless renderer helper (`flikicli.exe`), the FFmpeg sidecar used for muxing, a virtual audio capture driver for voice previews, and the Chromium-based preview runtime. Voice and avatar catalogs are fetched on first sign-in.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 4 cores, 2.0 GHz | 8 cores, 3.2 GHz or better |
| RAM | 8 GB | 16 GB |
| GPU / Display | DirectX 11 GPU, 1280x720 | DirectX 12 GPU, 1920x1080, 4 GB VRAM |
| Storage | 6 GB free on system drive | 25 GB free SSD, projects on same volume |
| Upload bandwidth | 5 Mbps up | 25 Mbps up (voice + clip sync) |

## Key Features

* **Prompt to Storyboard** , converts a text prompt into a numbered scene list with suggested visuals and matching voice selects.
* **Script Narration** , splits a pasted script into scenes and assigns per-scene AI voices with pause and emphasis markers.
* **Avatar Overlays** , places a lip-synced presenter avatar on any scene at a settable corner and scale.
* **Caption Studio** , generates caption tracks, allows word-level timing nudges, and exports SRT or VTT alongside the video.
* **Stock Clip Matching** , queries the bundled stock library per scene and swaps clips in place without breaking the timeline.
* **Music Bed Control** , attaches a looping music bed with per-scene ducking under the voice track.
* **Batch Render Queue** , queues multiple projects and renders them sequentially in the background while the editor stays open.
* **Headless CLI Render** , invokes `flikicli.exe` to render projects from scheduled tasks or CI without the GUI.

## Configuration

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\FlikiAIPro\` | Editor cache, preview thumbnails, waveform scratch files |
| `%LOCALAPPDATA%\FlikiAIPro\projects\` | Default project working directory with `.fliki` scene graphs |
| `%APPDATA%\FlikiAIPro\config.json` | User preferences, keybinds, voice defaults, CLI token |
| `%APPDATA%\FlikiAIPro\voice_catalog.json` | Cached voice and avatar catalog from the last sign-in |
| `%PROGRAMDATA%\FlikiAIPro\logs\` | Machine-wide render and update logs in rolling 10 MB files |
| `%LOCALAPPDATA%\FlikiAIPro\ffmpeg\` | FFmpeg sidecar binary used for mux and caption burn-in |

| Setting | Default | Notes |
|---|---|---|
| `render.engine` | `balanced` | Switches cloud vs local compose; see Engine Comparison |
| `render.concurrency` | `2` | Parallel scene uploads; raise on 25 Mbps+ links |
| `voice.default` | `en-US-Ava` | Used when a scene has no explicit voice assigned |
| `captions.burnIn` | `false` | Bakes captions into the master video on export |
| `update.channel` | `stable` | Options: `stable`, `beta`, `lts` |
| `telemetry.enabled` | `true` | Sends crash dumps and render timing only |
| `autostart.renderQueue` | `false` | Resumes the render queue when Windows signs in |

## Engine Comparison

Fliki AI Pro exposes four render engines selectable per project in Settings > Render Engine. Measured on a 10-minute 1080p30 project with 62 scenes.

| Engine | Where It Runs | Approx. Render Time (10 min project) | Typical Upload Volume | When to Pick |
|---|---|---|---|---|
| `cloud-fast` | Cloud, priority pool | 3 to 5 min | 220 MB | Deadline work, low local GPU |
| `cloud-standard` | Cloud, shared pool | 8 to 14 min | 220 MB | Default for most users |
| `hybrid-local` | Local compose + cloud voice | 6 to 9 min | 180 MB | Limited bandwidth, mid GPU |
| `local-only` | Fully local, bundled models | 18 to 30 min | 0 MB | Air-gapped or privacy-constrained setups |

Voice synthesis latency per scene ranges from about 1.4 s on `cloud-fast` to 4.5 s on `local-only` with the small voice model. Avatar lip-sync is only available on the cloud engines; `local-only` skips avatar overlays and logs a warning.

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| New project | `Ctrl+N` |
| Open project | `Ctrl+O` |
| Save project | `Ctrl+S` |
| Render current project | `Ctrl+Shift+R` |
| Add scene after current | `Ctrl+Enter` |
| Split scene at playhead | `S` |
| Regenerate selected scene | `Ctrl+G` |
| Toggle caption track visibility | `Ctrl+Shift+C` |
| Mute music bed during preview | `M` |
| Open render queue panel | `Ctrl+Shift+Q` |
| Export SRT for current project | `Ctrl+Alt+S` |
| Cycle render engine preset | `Ctrl+Alt+E` |

## Command-Line Options

`flikicli.exe` ships in the install directory and accepts the following flags. All flags are also valid as `key=value` overrides in `%APPDATA%\FlikiAIPro\config.json`.

| Flag | Argument | Purpose |
|---|---|---|
| `--project` | path to `.fliki` file | Project to render or inspect |
| `--prompt` | text or `@file.txt` | Build a project from a prompt or script without opening the GUI |
| `--engine` | `cloud-fast`, `cloud-standard`, `hybrid-local`, `local-only` | Overrides `render.engine` for this run |
| `--voice` | voice ID, e.g. `en-US-Ava` | Default voice for scenes without an explicit assignment |
| `--captions` | `burn`, `sidecar`, `none` | Caption output mode on export |
| `--out` | folder path | Destination folder for the rendered MP4 and sidecar files |
| `--queue` | none | Appends the job to the persistent render queue instead of running immediately |
| `--log-level` | `error`, `warn`, `info`, `debug` | Verbosity written to `%PROGRAMDATA%\FlikiAIPro\logs\` |

```
flikicli.exe --project "%USERPROFILE%\Videos\launch.fliki" --engine cloud-fast --captions sidecar --out "D:\renders" --log-level info
```

| Exit Code | Meaning |
|---|---|
| `0` | Render completed and files written to `--out` |
| `2` | Invalid project file or unreadable scene graph |
| `3` | Authentication or token expired |
| `4` | Cloud render failed after retries; job left in queue |
| `5` | Local FFmpeg mux failed, usually a locked output file |

## Troubleshooting

### Render queue stalls at "Uploading scene 1"

The queue shows an active job that never advances past the first scene, usually a blocked HTTPS egress or an expired token.

1. Open Settings > Account and click Re-authenticate to refresh the CLI token.
2. Run `Test-NetConnection api.fliki.ai -Port 443` in PowerShell and confirm the result is `TcpTestSucceeded : True`.
3. If a corporate proxy is in use, set the system proxy in Windows Settings; Fliki AI Pro reads WinHTTP settings.
4. Switch `render.engine` to `hybrid-local` and re-queue the job to bypass the cloud upload step.

### Preview playback tears or drops frames on 4K monitors

Preview decoding competes with the Chromium runtime for GPU resources, especially on hybrid graphics laptops.

1. In Settings > Preview, set Preview Quality to 720p for editing and reserve 1080p for final review.
2. Open Windows Settings > System > Display > Graphics and force `FlikiAIPro.exe` to the discrete GPU.
3. Disable hardware acceleration in Settings > Preview if the driver is older than the vendor's current branch.
4. Close other Chromium or Electron applications that share the GPU process budget.

### Captions drift out of sync after editing a scene

Trimming or reordering scenes can leave caption timings anchored to the old scene boundaries.

1. Open Caption Studio and click Re-time to Scene Boundaries.
2. Confirm each scene's voice track is not set to a custom offset in the scene inspector.
3. Export to SRT with `Ctrl+Alt+S` and verify timing in a player before burning in.
4. If drift persists, delete the caption track and regenerate with `Ctrl+Shift+C` toggled off and on.

### Installer fails with "side-by-side configuration is incorrect"

The Visual C++ runtime or the bundled virtual audio driver is missing or corrupted.

1. Install the latest Microsoft Visual C++ 2015-2022 Redistributable (x64) from Microsoft.
2. In Device Manager, remove any "Fliki Virtual Audio" entry under Sound, video and game controllers.
3. Re-run the installer with `FlikiAIPro-Setup.exe /repair` from an elevated prompt.
4. If the error repeats, check `%PROGRAMDATA%\FlikiAIPro\logs\installer.log` for the failing component name.

## FAQ

### Can I keep projects on a network share or OneDrive folder?

Yes, but only with the caveat that the local cache in `%LOCALAPPDATA%\FlikiAIPro\projects\` still holds waveform and preview scratch files. Point the project path at the synced folder and let OneDrive or the share handle the `.fliki` files, and expect slower saves on high-latency links.

### Does the CLI need the GUI to be open?

No. `flikicli.exe` runs headless and authenticates from the token in `%APPDATA%\FlikiAIPro\config.json`. It is safe to schedule from Task Scheduler, but the first run after a token rotation must happen while the GUI is signed in at least once.

### How do I use my own recorded voiceover instead of an AI voice?

In the scene inspector, switch the voice source from AI Voice to Imported Audio and select a WAV or MP3 file. Fliki AI Pro keeps caption timing from the imported audio and disables lip-sync on scenes where the AI voice is replaced.

## Notes

Fliki AI Pro is a third-party application; Fliki, Windows, FFmpeg and all referenced voice and avatar names are trademarks of their respective owners. This page documents behavior of the current Windows build and is not an official vendor publication. Feature availability depends on the account tier and region.