# Video on one timeline

Times in MCP edits are ticks of 1/60 s even in a 29.97 fps project. The examples use tool arguments with the revision omitted. Read `get_context` on the same connection before each write, compare state, and include the reviewed revision when required. Use IDs obtained from the reply. Keep source media intact.

## Start with the cut

1. Read `list_assets`. Reuse the ID if the video is already there. An external video shows `storage="linked"` and `fileName`. Its full path stays on the artist's computer. A file inside the project shows `storage="project"` and a relative `path`. To add an external video, ask the artist to select it in **Assets → Import**. For a source you already have in a project folder such as `Inputs`, pass a relative path without symlinks, URLs or playlists. Check that the video and audio streams decode.
2. `import_asset(path="Inputs/Cut.mp4",background=true)` follows the artist's `videoImport` preference. On a new installation, `storage="link"` uses that file in place. Pass `storage="copy"` to store a managed copy in the project. Leave out storage for other media. Its `group` is a ticket. Poll `get_context` for the matching `importTicket`, `importState`, `importPercent` and `importFailure`. On `done` use `importResult` as the asset ID. If the ticket changed, inspect `list_assets` before retrying. To stop your own active import use `cancel_import(group=ticket)`. Synchronous imports return the asset ID in `group` directly.
3. On an empty project, `edit_clips(action="append",frame=0,asset=id)` starts the first scene. Check length, layer order and playhead. Append additional shots for a rough cut or use `edit_clips(action="insert",frame=f,start=120,asset=id)` to place a new layer at tick 120. Existing clips keep their times. Audio from both layers plays in an overlap.
4. Open the relevant scene or nested instance, then seek using `open_view(view="canvas",frame=f)`. Check the landed scene and `sceneFrame`. On a linked source, all placements of the same local time share the edit. See [linked shots](scenes.md).
5. The song is an [ordinary Main audio clip](audio.md). Its position and source trim are editable. For an MV, import the soundtrack and `set_soundtrack(mode="keep",asset=song)` after checking end time, or use `fit` to adjust the project length when safe. Listen for accidental camera audio. Use `list_audio` for the current mix and `list_properties` for `.gainDb`, `.pan` and `.mute`. Use `edit_track(action="static",channel=…,value=…)` before animation, or propose keys for fades.

## Resolve media issues

1. Read each asset's `mediaState` in `list_assets`. List all `offline` and `changed` items with ID, file name and affected layers. A disconnected drive may only need reconnecting. Never substitute a take based on the name alone.
2. The artist can use **File → Media issues** to choose external files. Through MCP, use `edit_asset(action="find_missing",path="Restored")` to match files directly inside a project subfolder. For one file use `edit_asset(action="relink",asset=id,path="Restored/Take.mp4")`. Use `edit_asset(action="review_video",asset=id)` when the video changed at its existing location.
3. Keep the returned `group` as your ticket. Poll `get_context` while `importTicket` matches. On `confirm`, compare `replacement.old` and `replacement.new`. Explain how many clips use the asset (`uses`) and how many would lose sound (`missingStreams`). A shorter video can hold on its final frame. A missing stream can silence clips. Ask the artist before applying a different file. Only after approval call `edit_asset(action="use_replacement",asset=id,ticket=ticket,confirmed=true)` with a fresh revision. Decline with `cancel_import(group=ticket)`. Leave the artist's own picker and other tickets alone. Python execution always requires separate local approval.
4. On `done`, check `importResults`, `importUnmatched` and `list_assets`. Brief context shows the first eight IDs. If `importResultCount` is larger, request `get_context(mode="full")` for the complete list. On `failed` read `importFailure`. Check affected shots and sound before saving. File replacements preserve the asset ID and edit timing across all uses. Undo changes the project references only. It cannot restore overwritten bytes.
5. When moving a project, `edit_asset(action="collect",asset=id)` copies one external video into the project. `edit_asset(action="collect_all")` collects all external videos. Check disk space and approval for copying large sources, wait for completion, verify storage, then save the project. Copy the whole project folder. Links to outside files depend on the local user and project location.

If the running editor lacks these fields or actions, check the advertised schema and ask the artist to locate the files. Keep original paths and approval decisions intact.

## Soundtrack and media batches

- An artist can drop a video on the empty canvas or timeline to start, drop a song to start a timeline with one editable recording, or drop a selection of videos to place them in order. **Import** and the Assets pane support multiple files. A drop onto Assets only catalogs the media. If someone edits during an import, check the library before retrying or adding footage.
- MCP imports one source at a time. Use `import_asset(path="Inputs/Song.flac",background=true)`, wait for that ticket, inspect the audio entry in `list_assets` and use `set_soundtrack(mode="keep",asset=importResult)`. Starting with the song creates the initial scene. Add other recordings with `edit_audio(action="place",asset=id,frame=f,start=t)`. Open and verify the actual waveform and duration before marking beats.
- Original PCM or floating-point WAVs are copied unchanged. Studio decodes MP3, M4A, FLAC, AAC, Ogg audio, Opus, AIFF, WMA, AC3, MKA and WebM audio (.weba) into a 48 kHz stereo float WAV in Assets/Audio. Audio input and decoded clip each have a 512 MiB limit. For sample-critical material prefer the artist's lossless master. Lossy encoders can add samples around the music. Use the decoded file and the actual first beat as the timing reference.
- To change the mix without moving existing cuts, import the new master under a new name, compare offsets and the ending, check whether resetting the guide to zero is appropriate, then use `keep` and inspect the last scene and a short range with audio. The previous soundtrack stays available in Assets.

## Which clock?

| Field | Clock |
|---|---|
| `frame` | Current project playhead after seeking. This is also the split point. |
| `first`, `start` and `duration` | Position and length in the open scene's source. A trimmed placement can start at local tick 500 while its project playhead is 0. |
| `mediaIn` | Fractional source ticks in the video file, independent of the project length. |
| `offset` for slip | Signed shift in timeline ticks, preserving the clip's position. |

For example, after checking the footage has enough handles, take 3 s from 20 s into a file. On a six-second untrimmed scene, seek to its first frame `f` and use `edit_video(group=clip,frame=f,action="timing",first=0,duration=180,mediaIn=1200,speed=1,repeat=false)`. Verify the first and last pictures at project ticks `f` and `f+179` and the cut at `f+180`. Don't pass media time as the playhead.

| Gesture | MCP |
|---|---|
| Drag the body, trim an edge, split at cursor (Ctrl+B) | `edit_video` with `move` and `first`, `trim` with `first,duration`, or `split`. Split copies animation and effects. Inspect both resulting IDs. |
| Split a selection (Ctrl+B or Ctrl+K) | `edit_clips(action="split_selected",members=ids,frame=f)`. Read `members` in the result for the right halves. For a single layer use `edit_layer_range(action="split",group=id,frame=f)`. Scissors (C) cuts at the pointer. V or Esc returns to selection. |
| Cut all unlocked 2D, video and audio clips (Ctrl+Shift+B) | `edit_clips(action="split_all",frame=f)`. This affects unselected rows too. Pass explicit members to `split_selected` for timed 3D objects. |
| Trim several starts or ends | `edit_clips(action="trim_start",members=ids,frame=f)` keeps from the playhead, `trim_end` keeps through it. In 2D canvas use Q or W. Supply a nonzero `offset` to move every edge by the same signed number of ticks instead. |
| Shift-drag the join, Alt-drag within a clip | `edit_clips` with `roll` and the **right** group plus new local `start`, or `slip` with group and `offset`. Check the handles on both sides. |
| Place or reorganize clips | `edit_clips` with `insert` (asset or source and start). For a non-overlapping sequence use `reorder` (group and start) or `close_gaps` explicitly. N toggles snapping. Alt temporarily bypasses snapping on an edge. |
| Change scene duration | Use `edit_clips` with `auto_length` or `fixed_length` on a source opened on its own. For a one-time fit, inspect `list_scene_sources` for `fitFrames` and `fitReason` before `edit_scene_source(action="fit",source=id)`. Use fixed length for cuts locked to a song. |
| Change speed, reverse, loop to scene end | `edit_video` with `speed` (signed multiplier, magnitude 0.05–8), `reverse` (same source interval) or `loop` and `repeat`. Check the new length and adjacent joins. |

`edit_layer_range` handles timed art and splits. Use `edit_scene_layer` for nested source trims and `edit_clips` for placing and sequencing picture layers. Use [transitions](scenes.md) at the actual join. Use `arrange_layer` for fit, fill and re-centering. Recheck crop, opacity, animated transforms and audio after a timing edit.

For captions, open `main` and import a UTF-8 SRT using `import_captions(path="Inputs/Subtitles.srt",frame=f,mode="project")`. Use `playhead` for file time zero at `f`, or `scene` for a source-local SRT. Cues become editable text layers in the active scene. A title on the project scene can span several cuts. In a child check source reuse before adding lyrics. Check font coverage, reading time and safe area at delivery dimensions.

## Keep a selection in sync

Read the active source and current `frame` from `get_context`. Each edit needs a fresh revision. Choose the member IDs explicitly. An MCP edit never assumes the artist’s selection.

- To cut a title, a linked picture and a second camera on tick 180, move to that tick, read the context and call `edit_clips(action="split_selected",members=[title,picture,camera],frame=180)`. Only layers crossing the cut split. Camera feeds follow the correct half. Linked sound follows once even if you include its own ID.
- Use `trim_start` without an offset to line up the selected starts at the playhead. With `offset=12`, each start moves later by 12 ticks, preserving stagger. `trim_end` with `offset=-12` removes 12 ticks at each end. Check locks first. The GUI skips protected clips and stops at the first media limit. An out-of-bounds or locked MCP batch returns an error without committing. One Undo restores a committed batch.
- Starts may move before zero, with one tick still visible. For example, moving a 120-tick clip to −30 leaves source ticks 30–119 visible at normal speed. The playhead and review clock stay nonnegative. Use `edit_clips(action="move",members=[id],offset=30,frame=f)` to bring it back. In the timeline, drag the arrow at the left of the visible bar. Check source offsets and the first audible sample.
- The right edge of a bar is the first tick after the clip. Check the last visible tick and its successor. A trim at the playhead using W keeps that tick. For a video with sound attached, the picture transition belongs to the upper lane. The lower waveform has its own audio handles. Use `set_layer_transition` and `set_audio_transition` separately.
- In the timeline, clicking a name, bar or waveform selects it without seeking. Shift-click another row to select a range. Ctrl-click toggles one item. Drag a selected edge for a shared trim. Shift-drag a shared picture edge only when you mean to roll the cut. Click the ruler to seek. Through MCP, `select_objects` also leaves the playhead alone. Use `open_view` for a deliberate seek.
- On the canvas, Shift-click toggles a layer on mouse release. Shift-drag moves one layer or the entire selection along the first dominant axis. Through `transform_objects`, use canvas mode and set the other delta to zero. For an existing animated position, check that the untouched axis keeps its original keys.

## Scrubbing and delivery

Use [visual review](review.md) to inspect the actual composite and compare the same ticks as you revise it. `review_scene` defaults to the open scene or placement, including a displayed draft. Its silent sheets can reveal a misplaced cut or a covered word. Check cadence and musical timing in a short movie with sound.

- While adjusting the cut, use `set_preview(mode="live",quality="auto")`. Auto chooses 960 or 640 px on the long edge based on load. Fixed choices are `draft` (640), `standard` (960) and `detail` (1920). Restore the user's setting after diagnosis. The player decodes nearby preview frames in the background with a bounded cache, including GPU-compressed Hap or Hap Alpha where supported. Export decodes source media separately. Keep originals available.
- A cold long-GOP seek can take longer than continuous play. Let the current picture settle and avoid sending a new seek each poll. Check `shotFrame`, `shotRevision`, `previewError`, `videoDecoder`, `videoOpens` and `hardwareFrames`. A hardware decoder accelerates supported video on capable PCs. It does not eliminate texture upload, scripting or seek costs.
- For repeatable motion review, open canvas with live preview. Use `preview_cache(action="start",frame=f)` with the fresh revision and current playhead. The same action is Shift+Enter in Studio. Poll `get_context` for `preRendering`, `preRenderNext`, `gpuRanges` and `diskRanges`. Green indicates ready GPU frames and blue indicates ready temporary disk frames. The planned end can be earlier than the chosen Out point if capacity is limited. Confirm the tick you care about is covered. `action="stop"` keeps finished frames. An edit, quality change or `action="clear"` can invalidate the cache. Leave the artist’s storage preferences as you found them.
- Compare a first seek across a cut with a repeated seek. Check `shotFrame`, `shotRevision`, `previewError`, `pendingAssets` and `editorP95Ms`. Let the frame resolve before judging the picture. Capture the workspace to inspect controls. Use a clean preview to check the image. Test reverse, variable-rate footage, rotation, alpha edges, fine text, seams, source audio and any nested scene at the join.
- `set_project_format(width=1080,height=1920,fps=29.97)` changes the project. Choose even sides from 64 to 4096. Choices are 12, 15, 23.976, 24, 25, 29.97, 30, 48, 50, 59.94 and 60. Fractional labels represent 24000/1001, 30000/1001 and 60000/1001. Reframe wide shots deliberately for shorts.
- After resolving drafts, use `preview_frame(frame=f)` or `render_range(first=0,last=179,fps=29.97)`. Zero through 179 covers three editing seconds. Boundaries are inclusive. Supply `source` for non-starting timelines. Omit fps and width to follow the chosen scene’s shape at the project’s short edge and frame rate. `width=0` keeps that default. The historical `width` presets 960, 1280, 1920, 2560 and 3840 request a **short edge** of 540, 720, 1080, 1440 or 2160, respecting aspect and maximum size.
- Poll `job_status` until complete or failed, inspect its output and verify actual dimensions, rate, first/last frame, sound and sync in the file. Keep playback measurements separate from offline encode time. Restore view and playhead when appropriate.

## Check the encoded movie

Once `job_status` reports a completed export, open that file. Check the first sound, last sound, cuts, important holds and any scene the artist called out. The optional [movie inspector](../scripts/inspect_cut.py) reads the file locally using the player's bundled Python, FFmpeg and FFprobe. It never changes the movie or the editor.

```powershell
& "$runtime/python.exe" -I -B -X utf8 "$skill/scripts/inspect_cut.py" $movie --mix $originalMix
```

Use the player’s Runtime folder for `$runtime` and the extracted skill folder for `$skill`. Use `--mix` only when the entire recording should play unchanged, starting on the first frame. Omit it for a trailer, a deliberate time change or a different mix.

- For a constant-rate Studio export, compare `decodedFrames`, size, fps and audio tracks with the requested delivery. The program decodes every frame, looking for near-black pictures and runs of very little movement lasting at least 0.8 seconds. It reports counts and up to 20 intervals of each kind in seconds. Inspect the intervals. Fades, held drawings and titles can all appear in that list.
- For a matching recording, the program compares up to five mono excerpts of up to six seconds each. Positive `offsetMs` means the export sounds late. Check the beginning, middle and end for drift. `gainDb` measures the approximate level change. A quiet, ambiguous or weak match gives no reliable timing. Repeated beats, a different edit or an offset over half a second can prevent a match.
- These measurements cannot tell whether an expression looks right or a word appears on its syllable. Compare the actual pictures and sound. Report which cues you checked.

## Export scope

In the GUI, **Save to** picks a local MP4. The suggested name is `Project - Scene.mp4`. **Replace** is an explicit user choice. **Show in Explorer** selects the completed file. MCP exports still choose a free filename inside the project. Get the real path from `job_status`.

| Desired cut | `source` on `preview_frame` or `render_range` | Inclusive edit ticks |
| --- | --- | --- |
| Starting scene | omit or use `"main"` | Project timeline |
| Any full scene including a separate short | Its ID in `list_scene_sources` | Local ticks from zero to `frames - 1` |
| One use of a scene, hearing its surrounding mix | Its `placements[].path` | Within that placement’s `first..last` on `clock` |
| Whole parent composition including overlays and reframing over the same time | Placement’s outer `clock` | Same placement range |

The **Export video** dialog initially chooses the open scene. It also offers **In edit** for the current placement. MCP has a stable default of the starting scene, even after navigation. For an artist asking for a short, confirm the actual scene, shape, range and sound rather than changing the global project format.

For optional job-level control on `render_range`, pass `acceleration="auto"` or `"software"`. Omission follows preferences. CPU encoding still draws the scene on the GPU. Inspect `job_status` for `source`, `encoder`, `transfer`, `adapter`, `attempts`, `fallback`, `completed`, `total`, `seconds` and `renderFps`. A retry can restart the video count from zero. Do not launch another job while one is retrying. A GPU name alone does not confirm hardware encoding. On Windows Studio tries compatible routes then x264. Use the measured transfer and codec labels. Report real job performance separately from playback and from a test chart.
