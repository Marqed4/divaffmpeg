# CONTEXT.md

Working context for divaffmpeg. It is for me (and any AI assistant) to pick the project back up. No earlier divaffmpeg context file had been shared, so this one is built from the 2026-11-08 session. Keep it out of the public repo unless I say otherwise.

Section 1a is a map of the whole system. It must always be in this file (see section 6).

## Standing rules
- No em dashes, in code, docs or commit messages. Short commit messages.
- Never put a `<placeholder>` or a "change this" variable in a runnable shell block. Use the real value, or ask for it first.
- Commit and push commands only after I confirm the change works, as separate blocks.
- Keep each file's original line endings. The Rust files in the screens folder are CRLF, so a rewrite as LF makes the whole file show as changed in git. This CONTEXT.md is LF.
- Start from the latest copy of a file I have shared.
- Edits stay surgical: touch only what the change needs. Do not reformat or reorder untouched code.
- Keep section 1a (the system layout map) in this file at all times, and keep it current.

## 0. Where we left off (read this first)
Last session: 2026-11-08. Nothing below has been compiled or run, unless it says so. Two patches are waiting: the first (screens) and the second (logging). They touch different files.

### Second patch: logging (2026-11-08, delivered, NOT applied, NOT compiled against the full project, NOT run)
- Asked for: "improve the logging for this TUI". Only logging was changed.
- Was wrong: log writes used `?`, so a full disk or a locked file ended `main` with the terminal still in raw mode on the alternate screen. Messages said "State: X" after `current_scene` had already changed, and the video, audio and image sub-screen was never named. Timestamps had no date and were UTC. No levels, no session start or end, no panic or error record, no resize record, and old logs were never deleted. The fallback folder was the current directory.
- New file, `logging.rs` (goes next to `main.rs`): a global logger. `init()` makes the log file and returns its path, `info`, `warn`, `error` write one line each, `finish(reason)` writes the closing line. Lines look like `2026-11-08 12:47:17.509 INFO  message`, in local time. Write errors are swallowed, so logging can never stop the app. The session header lists version, OS, exe, working folder, arguments, terminal size and log path. A panic hook writes the panic with a backtrace to the log, then restores the terminal if the panic was on the main thread. Only the newest 20 logs are kept, older `DivaFFMPEG-*.log` files are deleted at start (the `KEEP_LOGS` constant). Other files in the folder are never touched.
- Changed, `main.rs`: the body of `main` moved into `run()`, and `main` now logs any error `run()` returns and the session end. A `TerminalGuard` is created right after raw mode is enabled and puts the terminal back on every exit path, including an early `?`. All 14 `writeln!(_file, ...)` calls are gone. One block after the key `match` now logs every screen change as `screen Home -> VideoProcessing/Default (key Enter)`, so every arm is covered, including ones that change the sub-screen. Typed text is never logged. The exit-screen quit and terminal resizes are logged. `log_dir()`, the `File`, `OpenOptions` and `Utc` imports and `last_logged_state` were removed.
- Unchanged on purpose: the `filename` passed to every `start_*` is still the log path, now from `logging::init()`. The jobs in `shared.rs` still append their own "Started", "finished OK" and "FAILED" plus stderr to that same file, in append mode, so both sources interleave in one file. Their lines have no date or level yet.
- Behavior changes to check: the file name and line times are now local time, not UTC. Old logs beyond 20 are deleted. With no `LOCALAPPDATA` (not Windows) the folder is `$XDG_STATE_HOME` or `~/.local/state`, then the temp folder, under `DivaFFMPEG/log`, never the current folder. `--version` and the usage text no longer matter for logs because `init()` runs after them.
- Checked: `logging.rs` was built and tested in a small separate crate (chrono 0.4, crossterm 0.28): the two pruning unit tests pass, and a run wrote the header, all three levels, a worker-thread panic with a backtrace and the closing line. The new `main.rs` was parse-checked with rustfmt against stub modules. It was NOT compiled, because `implementations` and `explanations` were not shared. The Cargo.toml dependency versions are [unchecked].
- Not done: job-level logging (add the date and level to the job lines, log the exact ffmpeg arguments and exit code through `logging`) needs `shared.rs`. Pressing Run is not logged in `main.rs`, since the job start line already records it. Resizing logs every size step, so a long window drag writes many lines.

### First patch: path, extraction, merge fixes (2026-11-08, delivered, NOT applied, NOT compiled, NOT run)
- Asked for: improvements to the screens module after a review of all 20 files. This patch is the first slice, the bugs that were certain from reading the code.
- Changed, `shared.rs`: new `set_extension(output, ext)`. It only counts a dot in the file name, so a folder such as `C:/me.v2/out` is not cut in half. New `spawn_ffmpeg_job_cleanup(args, log_path, job_name, cleanup)`: the same job as before, but it deletes the listed temp files once ffmpeg exits. `spawn_ffmpeg_job` now calls it with an empty list, so every other screen is unchanged.
- Changed, `audio_convert.rs` (`force_extension`), `image_convert.rs` (`force_image_extension`), `video_convert.rs` (`start_convert`) and `video_extraction.rs` (`start_extraction`): all four now call `set_extension`. Before this, the audio, video convert and extraction versions truncated at the last dot anywhere in the path. Only the image version was safe.
- Changed, `video_extraction.rs`: `-to` now sits before `-i`, next to `-ss`. With `-to` after `-i` it counted from the seek point, so a range with a start time ended early. Stills (every format except gif) now get `_%04d` added to the name unless the output already has a `%`, so frames no longer overwrite one file. The placeholder is now `frame.jpg`, not `frame_0001.jpg`.
- Changed, `video_merge.rs`: the concat list file in the temp folder is deleted after the job, success or failure.
- Not changed: `mod.rs` and every other file. Public names and signatures are the same, apart from the two new functions in `shared.rs`.
- Behavior change to check: extracting with a typed output such as `shots.png` now writes `shots_0001.png`, `shots_0002.png` and so on. A single frame also gets the `_0001` suffix.
- Checked by reading and diffing only. There is no Rust toolchain in the sandbox, so `cargo check` has not been run. The code already uses `Option::is_none_or`, so Rust 1.82 or newer is needed [seen].
- Correction to my review: I said `video_resize.rs` skips `.trim()` in its emptiness checks. That was wrong, because `strip_quotes` trims and the width and height are trimmed before the check. Nothing to fix there.
- Not done: see section 3.

## 1. The project
divaffmpeg is a terminal UI, Rust with ratatui and `ratatui_textarea`, that wraps the ffmpeg command line. Each operation is a screen: a state struct that reads its text fields, builds an ffmpeg argument list and starts a background job. The job streams progress from ffmpeg's stderr and writes a log. Windows first: example paths are `C:/Users/you/...` and the ffmpeg lookup only knows `.exe` names [seen]. The temp file prefix `diva_ffmpeg_merge_` is where the name comes from [seen]. The repo location and crate name are [unchecked].

## 1a. System layout map (ALWAYS KEEP THIS SECTION, see section 6)
Tags: `[seen]` means it appears in a file I shared, `[stated]` means I said it or it is written elsewhere in this file, `[unchecked]` means inferred and not confirmed. Fix a tag the moment a file proves it wrong.

### Runtime picture
```
TUI app, ratatui [seen from imports]
  |- main.rs: run(), Scene state machine, event loop, rendering [seen]
  |    main() wraps run() and logs the result; TerminalGuard restores the terminal
  |    calls cycle_value, sync_duration, sync_dimensions, apply_lock,
  |    start_*, poll_job and reads job() every tick [unchecked, inferred
  |    from the public methods]
  |- logging.rs: OnceLock logger, init, info/warn/error/finish, panic hook,
  |    prune to 20 logs. Log dir: %LOCALAPPDATA%\DivaFFMPEG\log [seen]
  |- home.rs, video.rs, audio.rs, image.rs, background.rs, component.rs,
  |    styles.rs, hidden.rs: scene and UI code [seen, read for context]
  |
  '- screens module [seen]
       |- one State + Field enum per operation
       '- shared.rs: FieldSet, MenuState, FfmpegJob, spawn_ffmpeg_job
              |
              v   std::process::Command, stderr piped, own thread
            ffmpeg / ffprobe
              bundled .exe next to the app, else PATH [seen]
              log file at log_path (the session log from logging::init),
              appended per job [seen]
```

### Files in the screens folder (folder path is [unchecked])
- `mod.rs`: declares every module, re-exports `FfmpegJob`, `FieldSet`, each `XField` and `XState`, and the slider helpers `crf_quality_label`, `crf_ratio`, `speed_label`, `speed_ratio`, `gain_label`, `gain_ratio`, `quality_label`, `quality_ratio`, `strength_ratio` [seen].
- `shared.rs`: `ffmpeg_binary`, `ffprobe_binary`, `FieldSet`, `MenuState<F>`, `cycle`, `FfmpegJob` (`poll`, `ratio`, `status_text`), `spawn_ffmpeg_job`, `spawn_ffmpeg_job_cleanup`, `parse_timestamp`, `parse_tagged_timestamp`, `format_timestamp`, `probe_duration`, `strip_quotes`, `set_extension`, `default_output_path`, `new_path_field`, and the video value types `ConvertCodec`, `ConvertFps`, `ExtractionFps` [seen].
- Video: `video_convert.rs` (format, codec, resolution, fps, CRF presets), `video_compress.rs` (codec, fps, CRF slider), `video_trim.rs` (`-ss`/`-to`, `-c copy`), `video_merge.rs` (two clips, concat demuxer, `-c copy`), `video_extraction.rs` (still frames), `video_resize.rs` (scale, aspect lock, ffprobe size) [seen].
- Audio: `audio_convert.rs` owns the audio option types (`AudioFormat`, `AudioBitrate`, `AudioSampleRate`, `AudioChannels`) plus `push_encode_args` and `force_extension`. `audio_extract.rs` (copy or re-encode, `ExtractMode`), `audio_trim.rs`, `audio_speed.rs` (`atempo` chain, 0.25x to 4x), `audio_fade.rs` (`afade`, needs the probed length), `audio_volume.rs` (`volume=NdB`) borrow from it [seen].
- Image: `image_convert.rs` owns the image option types (`ImageFormat`, quality helpers) plus `push_quality_args`, `push_keep_quality_args`, `force_image_extension`, `resolve_output`. `image_resize.rs`, `image_compress.rs`, `image_crop.rs`, `image_rotate.rs`, `image_filter.rs` borrow from it [seen].
- Not seen: the `implementations` module (the screens folder above) as a folder path, `explanations.rs`, `Cargo.toml`, any ffmpeg folder, any tests [stated].

### How a screen works (the longest path in the app)
1. The UI owns an `XState`. `menu.focus_field()` says which field has focus, `cycle_value(forward)` changes list and slider fields [seen].
2. Text fields are `TextArea`s read with `lines().join("")` and cleaned with `strip_quotes` [seen].
3. Trim, Extraction and the audio Trim and Fade screens call `probe_duration` after the input path is confirmed. Video Resize calls `sync_dimensions`. When the UI calls these is [unchecked].
4. `start_*(log_path)` builds `Vec<String>` args and calls `spawn_ffmpeg_job`. Bad input makes it return with no message [seen].
5. The job thread appends a "Started" line to the log, runs ffmpeg, sends `Duration` and `Time` values parsed from stderr, then `Done(Result)`. It appends "finished OK" or "FAILED" plus the full stderr to the log [seen].
6. The UI calls `poll_job()` each tick and draws `job().ratio()` and `status_text(verb)` [unchecked, inferred].

### Conventions the pieces agree on
- File name is `video_`, `audio_` or `image_` plus the operation.
- Each file has an `XField` enum with `impl FieldSet` (the order is the tab order), a `type XMenuState = MenuState<XField>`, an `XState` with `new`, optional `cycle_value`, `job`, `poll_job`, and a `start_*`.
- A blank output path becomes `name_suffix.ext` next to the input through `default_output_path`.
- The audio and image screens force the extension of the chosen format through `set_extension`. Video Convert and Extraction do the same.
- Lossless audio formats skip `-b:a`. Audio screens use `-vn`. Image screens use `-frames:v 1`.
- Image screens that keep the input format call `push_keep_quality_args` so a JPG or WebP is not re-saved at the soft default.
- Comment dividers look like `//                      <-- NAME -->`.

## 2. Notes from the shared files
- Trim screens use `-ss` and `-to` before `-i` with `-c copy`. A stream copy on video lands on keyframes, so cuts are not frame exact [seen in comments].
- `video_compress.rs` and `video_resize.rs` never set an audio codec or `-pix_fmt`, so ffmpeg picks defaults [seen].
- `video_convert.rs` sets no audio codec either, so a container that rejects the source audio (for example webm with AAC) can fail [unchecked, from ffmpeg behavior, not run].
- `video_merge.rs` uses `-c copy`, so clips with different codecs or sizes will fail or play wrong [unchecked, not run].
- `probe_duration` runs `ffmpeg -i` and reads the `Duration:` line. `parse_timestamp` only accepts `HH:MM:SS` [seen].
- `-y` is always passed and no screen checks that the output differs from the input [seen].

## 3. Open decisions and to-dos
- [ ] Apply the second patch (logging) and run `cargo check`. Then start the app, move through a few screens, quit, and read the newest log: it should show the header, `screen A -> B` lines and a closing `session end` line.
- [ ] Apply the first patch, run `cargo check`, then test: an output folder with a dot in its name, an extraction with a start time, and a merge (the list file should be gone from the temp folder afterward).
- [ ] Send `Cargo.toml` and the folder path of the screens module (the entry point and UI code have now been seen).
- [ ] Job-level logging: send `shared.rs` so the job lines get a date and level, the full ffmpeg argument list and the exit code, written through `logging`.
- [ ] Surface errors: make each `start_*` return `Result<(), String>` and show the message. This changes every caller, so it needs the UI code first.
- [ ] Split `build_args()` from the `start_*` functions and add unit tests for `atempo_chain`, `ImageEffect::filter`, `push_quality_args` and the new `set_extension`.
- [ ] Video encode defaults: audio codec, `-pix_fmt yuv420p`, `-preset`, and `-c:a copy` where the audio does not need to change.
- [ ] Guard against output equal to input, and drop `-y` or ask before overwriting.
- [ ] Job cancel (kill the child process), and cap the stderr lines kept in memory.
- [ ] Use ffprobe for the length probe, and accept `90` and `1:30` as timestamps.
- [ ] Cross-platform ffmpeg lookup (no `.exe` assumption).
- [ ] Share the repeated job and path-reading code (`job`, `poll_job`, reading a `TextArea`) in one helper.
- [ ] Trim with an optional re-encode for frame-exact cuts. GIF palette for better GIF quality. Presets. Batch queue.

## 4. Build, run, inspect
- Build and run commands are not known yet. I have not seen `Cargo.toml` [unchecked]. Ask for them before writing any shell block.
- The sandbox I work in does have `cargo` and `rustc` (1.97.0 seen on 2026-11-08), so an earlier note saying otherwise was wrong. The full project still cannot be built there because the `implementations` and `explanations` modules have not been shared, so I can only parse-check `main.rs` and test `logging.rs` on its own.
- Logs are in `%LOCALAPPDATA%\DivaFFMPEG\log` as `DivaFFMPEG-<local date>_<time>.log`, the newest 20 are kept [seen in logging.rs].
- ffmpeg is looked up in this order: next to the exe (`ffmpeg.exe`, `ffmpeg/bin/ffmpeg.exe`, `ffmpeg/ffmpeg.exe`), then in debug builds `ffmpeg/bin/ffmpeg.exe` under the crate folder, then `ffmpeg` on PATH [seen].
- Each job appends to the log file given as `log_path`. Read it first when a job fails: it holds the full command line and the full stderr [seen].

## 5. Workflow I like
- Claude sends the changed files in a zip for apply-zip, each file keeping its original line endings, with this CONTEXT.md in the same folder as the patch. New files are called out with where they go.
- I have not seen the apply-zip script for this project. Which folder it unpacks into is [unchecked]. The files in the zip are flat, so confirm the target folder.
- Short answers, no em dashes, return working files directly, preserve my wording when editing.

## 6. How to update this file (instructions for Claude)
- Update it every session that changes code. Start from the latest copy I share, keep what is still true, fix what is not.
- Section 0 gets one dated entry per change, newest first: what was wrong, what was asked, what changed, in which files, how to tune it, what was NOT done and why.
- Mark status honestly: `delivered`, `applied`, `built`, `NOT run`, `NOT compiled`. Never write that something works until I confirm it.
- If a first attempt was wrong, say so in one line and say it was replaced.
- Write only what I stated or what is in a file I shared. Mark anything else as unchecked.
- Never include API keys, tokens or anything from `.env` files. No em dashes. No placeholders in commands.
- Ship the updated file with the changed files.
- Section 1a (the system layout map) must always be in this file, for the reading assistant. Never delete it, shorten it to a link, or leave it stale. In every session that adds, moves, renames or removes a file, function, route or data shape, update the map in the same delivery. Keep its tags honest: `[seen]`, `[stated]`, `[unchecked]`.
