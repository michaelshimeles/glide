<img src="docs/screenshots/icon.png" width="96" alt="Glide icon">

# Glide Clean Speech

Record your screen on macOS, remove fillers and repeated phrases, then
review each cut in the transcript. This fork of [Glide](https://github.com/michaelshimeles/glide)
keeps your original recording intact.

[Install](#install) · [Set up speech cleanup](#set-up-speech-cleanup) ·
[Review cuts](#review-cuts) · [Build from source](#build-from-source)

![Audio panel showing two speech cuts, with numbered markers on the timeline](docs/screenshots/editor.png)

## Install

**Invited collaborators** can use the [latest private Mac installer](https://github.com/emanuellikesdesign/glide-clean-speech-releases/releases/latest)
on **Apple silicon with macOS 14 or later**. Sign in with the GitHub account
that accepted the invitation. GitHub shows a 404 if you don’t have access.
Anyone can [build from source](#build-from-source).

1. Download the `.dmg` file under **Assets**. The source archives are for the distribution repository.
2. Quit any running copy, open the disk image and drag **Glide Clean Speech** into **Applications**.
   Keep the disk image mounted if you plan to set up speech cleanup.
3. Launch the app from Applications. Allow screen recording and grant
   microphone or camera access as needed. Restart the app if macOS asks.

The installer is ad-hoc signed and Apple hasn’t notarized it. If macOS blocks
the first launch, compare the output of the following command with the
SHA-256 checksum on the private release page. Only if it matches and you
trust the download, go to **System Settings → Privacy & Security → Open Anyway**.

```sh
shasum -a 256 "$HOME/Downloads"/Glide-Clean-Speech-*.dmg
```

Build `a7bd8ca` includes Voxtral Mini Transcribe 3.1, Mistral 5 Nano cut
selection, **Re-analyse** and audio-based hesitation detection.
The screenshots use synthetic recordings.

## Set up speech cleanup

Recording, manual editing and export work without a Mistral account.
Automatic cleanup of English narration needs a local tool for word timing
and a personal Mistral API key for transcription and cut selection.

### 1. Install the local alignment tool

Install [Python 3.13 for macOS](https://www.python.org/downloads/macos/).
With the disk image mounted, open Terminal and run this once:

```sh
PYTHON=python3.13 sh "/Volumes/Glide Clean Speech/scripts/setup-alignment.sh"
```

If you built from source, run `PYTHON=python3.13 sh scripts/setup-alignment.sh`
from the repository folder instead. The script downloads the packages and
speech model, verifies the model checksum and prints **Installed English
speech alignment** when it finishes. You can then eject the disk image.

### 2. Add your Mistral API key

1. Sign in to [Mistral Studio → API Keys](https://console.mistral.ai/api-keys)
   with an account that has API access.
2. Select **New key**, name it `Glide Clean Speech`, choose an expiration
   date and follow the prompts. **Copy the key before closing the dialog.**
   Mistral only displays it once. [Mistral’s setup guide](https://docs.mistral.ai/getting-started/quickstarts/studio/activate-and-generate-api-key)
   covers account access and billing.
3. In Glide Clean Speech, click **Settings** in the toolbar or press **⌘,**.
   Paste the key into **API key** and click **Save key**.

<img src="docs/screenshots/mistral.png" width="500" alt="Mistral API key settings with the empty key field and Save key button">

Glide stores the key in macOS Keychain and checks it on the first request.
Use **Settings** to replace it or remove it from this Mac. To revoke it,
use Mistral Studio. The app and CLI share the same Keychain entry.
`MISTRAL_API_KEY` takes precedence whenever it’s set, even if it’s empty.

**Before you turn on cleanup:** If there’s no matching cached result,
Glide sends each full voice-over to Mistral, or the full microphone track
if there are no voice-overs. This includes trimmed audio. API usage may
incur charges. Editable `.glide` projects retain the full transcript,
including removed words. Share an exported video to share only the final edit.

## Review cuts

1. Open a recording with narration and turn on **Audio → Remove fillers**.
2. Play a numbered cut to hear the transition. Choose **Restore** to put
   the phrase back, or turn off **Remove fillers** to restore all cuts.
3. In **Transcript → Review**, click crossed-out words to restore them.
   Click underlined words to cut them again. **Clean** shows what remains.

For live narration, cuts shorten the video and audio together. With a
separate voice-over, only the narration gets shorter.

![Transcript review in light mode with a crossed-out filler and the current word highlighted](docs/screenshots/editor-light.png)

## Recording and editing

![Recording setup with a synthetic preview, microphone and system audio controls](docs/screenshots/home.png)

<details>
<summary>Recording, camera, timeline and export features</summary>

- **Recording**: display, window (picked on screen; follows the window), drag-selected area,
  USB iPhone/iPad; system audio and microphone on separate tracks; camera;
  countdown, pause/resume, restart, cancel from a floating pill-shaped control
  bar that stays out of the recording; hide desktop icons and the Dock;
  resize the window you record to a preset or custom size;
  configurable global shortcuts (default ⌥⇧⌘R); menu bar recorder.
- **Automatic zoom** from clicks with cluster targeting and edge snapping,
  spring physics and motion blur; manual and follow-mouse zooms.
- **Cursor** re-rendered at high resolution with smoothing, tilt, press
  feedback, idle hiding, click circles/ripples and optional click sounds.
- **Styling**: gradients (Dusk by default), colours, your own image or
  current desktop picture, image blur; padding, roundness, shadow, inset,
  crop, aspect ratios; laptop/phone/tablet device frames; style presets.
  Legacy generated wallpapers still render in existing projects, without a
  wallpaper picker. Every change shows on the canvas immediately and in the
  export.
- **One window**: Choose a source in the sidebar, then check audio levels,
  set the countdown and start recording below the preview. When you stop,
  the recording opens in the editor. Click the window title to open a recent recording.
- **Editor**: live GPU preview, timeline with clips, zooms, masks and camera
  layouts; split, trim, speed, typing speed-up; blur/pixelate/highlight
  masks with "data may be visible" warnings when the covered content moves
  (one click cuts that part); camera bubble and layouts; keyboard-shortcut overlay; on-device
  captions with Whisper (base/small/medium) or Apple Speech, editable;
  voice-over with ducking; on-device ML voice isolation
  ("Enhance voice"); background music; style presets; undo/redo.
- **Export**: MP4 (H.264/HEVC via VideoToolbox, zero-copy GPU → encoder),
  GIF with delta frames; 720p to 4K, 10–60 fps; quality presets with size
  estimates or "fit to file size"; "Export & copy" to the clipboard.

See `PERFORMANCE.md` for measured recording overhead and export speed, and
`PROGRESS.md` for the full parity table and verification notes.

</details>

## Build from source

Requires macOS 15+, Rust (2024 edition), Xcode and CMake (`brew install
cmake`, used to build whisper.cpp for captions). The scripts set `SDKROOT`
to Xcode's SDK; for a plain `cargo build`, do the same if CMake's compiler
check fails with "tapi error: malformed file":
`export SDKROOT="$(xcode-select -p)/Platforms/MacOSX.platform/Developer/SDKs/MacOSX.sdk"`.

```sh
git clone --branch clean-speech https://github.com/emanuellikesdesign/glide-clean-speech.git
cd glide-clean-speech
CMAKE_POLICY_VERSION_MINIMUM=3.5 scripts/build.sh
open "dist/Glide Clean Speech.app"
```

The local build uses the bundle name `Glide Clean Speech.app`. Keep it in
`dist/` if you already have the original Glide installed. For automatic cleanup,
follow [Set up speech cleanup](#set-up-speech-cleanup) above.

Normal builds hide iPhone/iPad capture. A unique build that needs it can restore
the existing implementation with:

```sh
FEATURES=ios-capture scripts/build.sh
```

If iPhone/iPad was selected previously, a normal build falls back to Display and
keeps the saved device id and other settings unchanged.

Build output goes to `~/.cache/cargo-target/screenstudio-rs` (override with
`CARGO_TARGET_DIR`), never into the repository.

## Command line

```sh
dist/glide                          # open the app
dist/glide record -t 10             # record the main display for 10 s
dist/glide record --area 200,150,1280,720 --mic
dist/glide export "~/Movies/Glide/Recording.glide" --height 1080
dist/glide export Project.glide --format gif
dist/glide devices                  # displays, windows, cameras, mics, iPhones
dist/glide check-masks Project.glide # where content under masks moves
dist/glide check-background Project.glide # every background option visibly changes a frame
dist/glide audio-check Project.glide --freq 880 # levels, and how much is a test tone
dist/glide transcribe Project.glide --engine whisper-small  # captions
dist/glide resize-window 1234 1920x1080 # window id from `glide devices`
dist/glide permissions --request
dist/glide synth demo.glide         # synthetic project (no permissions needed)
scripts/selftest.sh --screen        # end-to-end checks (plays a quiet test tone)
scripts/selftest.sh --audio         # just the audio round trip
scripts/bench.sh                    # performance measurements
```

### Inspect possible speech cuts (experimental)

The CLI uses the [same Mistral key as the app](#2-add-your-mistral-api-key).
Glide never writes the key to a project or `settings.json`.
Removing it leaves saved edits and cached results intact.

To inspect a recording without editing it, run:

```sh
dist/glide fillers Project.glide --dry-run --select
dist/glide fillers Project.glide --dry-run --model mistral-small-2603
dist/glide fillers Project.glide --dry-run   # timed detection only
```

This sends each full voice-over, or the full microphone track if there are
no voice-overs, to Mistral for transcription. It includes trimmed audio.
The project and captions stay unchanged. Glide caches transcripts and model
responses per project and request in `~/Library/Caches/Glide/fillers/`.
Delete that folder to clear them.

New transcriptions use [Voxtral Mini Transcribe 3.1](https://docs.mistral.ai/models/voxtral-mini-transcribe-3-1)
(`voxtral-mini-transcribe-3-1`) via multipart `audio/transcriptions`.
Glide supplies English filler phrases as vocabulary hints and retries HTTP
429 and server errors after 2, 5 and 15 seconds. With `--select`, [Mistral 5 Nano](https://docs.mistral.ai/models/mistral-5-nano)
selects phrases to remove from the indexed transcript. The preview shows
the remaining words. Both ends of each range are included, starting at
index 0. Check the text against the recording before relying on it.
Word selection has no audio timings yet.

`--model` implies `--select` and lets you compare models on the same cached
transcript. The default `mistral-5-nano` retries with Mistral Small 4 (`mistral-small-2603`)
on HTTP 404, 429 or server errors. If a response picks invalid or overlapping
ranges or deletes over 25% of a chunk, Glide falls back to locally flagged
fillers and repeats within the same limit.

With no selection or alignment option, Glide prints tentative cuts in seconds from each
track's start. Voxtral 3.1 provides segment timestamps only, so this preview
now needs the local alignment tool below unless an older timed result is cached.
Speech recognition can omit hesitations and repeats.

To preview the timed edits for English narration, install the local aligner
once (tested with Python 3.13), then add `--align`:

```sh
sh scripts/setup-alignment.sh
dist/glide fillers Project.glide --dry-run --align --model mistral-small-2603
dist/glide fillers Project.glide --dry-run --align --select --force
```

The script installs NumPy, ONNX Runtime and the quantized
[Wav2Vec2 Base 960h](https://huggingface.co/Xenova/wav2vec2-base-960h)
model in `~/Library/Application Support/Glide/alignment-v1/`.
Alignment runs locally after transcription and selection. Two passes check
the word boundaries. Glide skips uncertain joins and ranges that conflict
with existing trims, then reports the proposed cuts without saving.

Glide also looks for short voiced sounds between words. Review cuts labeled
`(hesitation)` in Audio: the detector was tuned on one recording and can
mistake other sounds for fillers or miss hesitations inside word boundaries.

Live narration cuts shorten the screen and microphone together. A voice-over
cut shortens only that narration file's playback, leaving the video length
and other tracks in place. The mixer crossfades each speech join over 20 ms.

### Apply and review speech edits

Open a project and choose **Audio → Remove fillers**. Analysis runs in the background and
sends the full narration (including trims) to Mistral on a cache miss.
Cancel discards the result; a request already in flight may finish.

Click a numbered timeline mark to play across the cut. Right-click it or
choose **Restore** in the inspector to put the phrase back. Switch cleanup
off to restore all remaining marks. Moving a cut boundary manually turns it
into a regular trim. Undo and redo treat each cleanup as a single edit.

**Re-analyse** replaces existing speech cuts, including manual restoration
decisions, only after analysis succeeds. It reuses matching cached responses.
The first re-analysis of a project transcribed with an older model sends
the narration to 3.1 if no matching 3.1 transcript is cached. Opening a
project with saved cuts does not trigger an upload.
The CLI equivalent is `dist/glide clean Project.glide --force`.

With the editor closed, the CLI can save or restore the same edits:

```sh
dist/glide clean Project.glide   # optional: --model mistral-small-2603
dist/glide export Project.glide -o cleaned.mp4
dist/glide clean Project.glide --restore
```

Glide stores the full transcript, word timings and cut decisions in
`project.json`, including speech you removed. Keep that in mind when
sharing the editable project. The original
media is unchanged. Preview, export and restore work offline. Opening a
cleaned project in older builds can discard the review data on save.

### Edit from the transcript

Open **Transcript** after cleanup. In **Review**, click crossed-out text to
restore a phrase. Click underlined text to cut it again. Each edit supports
undo and redo, and these choices remain available after reopening the project.
Click an ordinary word or timestamp to seek. Right-click a phrase to seek
without changing it.

**Clean** shows the narration that remains. **Copy clean text** works in
either view. The transcript follows playback and is separate from Captions.
Word timings are approximate. Voice-overs appear in separate sections.

For a project with older speech cuts, choose **Load saved transcript** or run
`dist/glide clean Project.glide --transcript` with the editor closed. This
uses the local aligner and requires the original project's cached transcript.
It keeps existing edits and only marks cuts still saved in that project.

## Layout

- `src/engine` — pure, tested model of every frame: springs, deterministic
  animator, time mapping, sizes, zoom, cursor, camera, captions, masks,
  device frames, typing detection.
- `src/render` — wgpu (Metal) compositor: one uber-shader with modes for
  backgrounds, shadows, the rounded window, blur, masks and device frames.
- `src/capture`, `src/recorder` — ScreenCaptureKit/AVFoundation capture and
  input logging into a `.glide` package.
- `src/media`, `src/export` — AVAssetReader decode, AVAssetWriter/VideoToolbox
  encode, audio mix, GIF.
- `src/app` — the egui app (Inter font): one editor-first window (recording
  setup when nothing is open, recent recordings off the title), recording widget,
  area picker, menu bar.
- `site` — the download page, a SvelteKit site deployed on Vercel. See
  `site/README.md`.

## Credits

Behaviour was reverse engineered from Screen Studio using REA and Claude
Code (see `analysis/SCREEN_STUDIO.md`). Glide is not affiliated with or
endorsed by Screen Studio or its authors and contains none of its code or
assets: wallpapers, cursors, device frames, click sounds and the app icon are
generated by Glide's own code.

- Capture pipeline, app chrome, menu bar and hotkey code build on
  [rec-rs](https://github.com/michaelshimeles/rec-rs) by Michael Shimeles
  (MIT OR Apache-2.0).
- Captions use [whisper.cpp](https://github.com/ggml-org/whisper.cpp) (MIT)
  through whisper-rs; Whisper models (MIT) are downloaded on first use.
- Behaviour analysis made with REA.
- Inter typeface by Rasmus Andersson (SIL Open Font License, `assets/fonts/OFL.txt`).

License: MIT OR Apache-2.0.
