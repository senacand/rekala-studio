# Audio editing in Rekala Studio

## Work from the artist’s timeline

Read `get_context`, `project_info`, `list_audio` and `list_assets`. Confirm the project ID, path, placement, dirty state, locks, current tick, revision and any pending take. Fetch context on the **same connection just before each write**, including view changes. Supply the revision from the state you reviewed. Pause if that state changes unexpectedly. The examples below omit revision for readability. `f` means the current project tick in the fresh context.

- `get_context.musicGuide` identifies the pinned clip. `audioClips` counts audio layers in the document. `soloCount` includes solos in other scenes. An empty guide path alone tells you nothing about whether the video has sound.
- `list_audio(offset=0,limit=64)` lists the active scene’s controls. Page by `next` until −1. Discover group IDs directly from `clips`. A nested placement can have a mixer with `hasAudio=false` when its source is silent. `inRange` checks the placement before extension by a transition. Mute, visibility, solo and parent gain still apply. `meters` reports sample peaks during playback with a −60 dBFS floor. Inspect `heldDbfs`, `peakFrame` and `over` for brief overs. A new play pass or a click on the meters clears the peak.
- Use `navigate_timeline(action="audio")` to show waveforms, including attached video and scene audio. `inspect_control(channel=group+".gainDb")` reveals Volume. Use `capture_workspace` to check the view. Keep the artist's filters, selection and view in mind when deciding what to restore.
- `start`, `duration`, `mediaIn` and transitions use **local source ticks**, 60 per second. A clip at local 30 for 60 ticks occupies 30 through 89. `projectFirst`, `projectLast`, the current `frame` and keys use **project ticks**. A trimmed parent can hide some of those keys. Read `sceneFrame` or `list_audio.localFrame` before placing sound in a child.
- The mix is evaluated from the outer scene through all live placements. Entering a child leaves playback on the same project clock. Put a continuous song in Main. Put a door click in a nested shot to have it repeat everywhere the shot appears. Duplicating the song in child scenes doubles it in the mix.

## Listen to a cue

Use `review_audio` on a connected Rekala Studio editor. Check `get_context.supportsAudioReview` and the available tools. Start with a phrase long enough to hear the lead-in. For a word near 00:39, try this call if the open timeline covers the range.

```json
{"first":2220,"last":2459,"delivery":"inline"}
```

Both endpoints count. These 240 ticks cover 00:37 through the end of 00:40. A request covers 1–480 ticks, at most eight seconds. The editor returns metadata followed by an MCP audio block. **Play the audio** with the host's audio tool. Never paste base64 into chat. If your client handles only text, use `delivery="file"` and play the WAV at `path`. The terminal helper does this by default. Read the temporary WAV while the link is active. Later reviews can evict it. The audio and picture tools share a history of up to eight reviews.

Choose the clock before comparing picture and sound.

- Omit `source` to hear the open edit. Use a placement path from `list_scene_sources` to hear the song and surrounding layers at their parent times. Stay within the placement's inclusive `first` and `last`.
- A scene source ID plays just that scene starting at local 0. A child that borrows the parent song may be silent on its own. To hear one clip, choose its `group` from `list_audio` for the requested scene. Its gain, mute, solo and parent routing still apply. A clip containing a complete mix cannot isolate the singer.
- The default take is `shown`. For a pending change, compare `original` and `draft` with separate calls. If the state is `rendering`, send only the returned `resume` arguments to `review_audio`. Reject stale results, check the current revision and repeat if needed.

If a consonant starts 1.35 seconds into the example, inspect tick `2220 + round(1.35 × 60) = 2301`. Call `review_scene` with `{"frames":[2299,2300,2301,2302,2303]}` on the same clock. Check the preceding pose, onset and release. For a sustained vowel, also sample the middle and end. After moving a cut or keys, repeat the check. These tools leave the playhead and project untouched. For simultaneous playback of picture and sound, use a short [movie export](video.md#export-scope) with permission.

`delivery="levels"` returns numbers only. `rmsDbfs[i]` measures tick `first+i` with a −120 dBFS floor. `peakFrame` is the strongest sample's tick, or −1 for silence. Use levels to narrow the search. Identifying words still requires hearing the recording. The 48 kHz stereo WAV contains 800 samples per channel per tick. It is a 16-bit listening copy. Check peak metadata for overloads and use the float stem export for mixing.

## Listening volume on this computer

The speaker and slider beneath the viewer affect playback across projects on this computer. Click the percentage for exact input or open **View → Preview volume**. The initial setting is 25%. The clip-row speaker changes the actual mix.

Read `get_context.previewVolume` (0–100), `previewMuted` and `previewRestoreVolume`. Change this personal preference only at the artist’s explicit request. For example, `set_preview_volume(value=12)` sets 12% and unmutes. Zero mutes. To restore after mute use the remembered positive level only when requested. Pass the fresh revision. This operation leaves the project, undo stack, waveform, meter, guide analysis and export alone. A muted preview can still show peaks on the mix meters. For a requested audible change in the finished video, edit the clip or scene bus.

## Recordings and the music guide

1. Copy authorized input files into a project-relative folder, then `import_asset(path="Inputs/Music.wav")`. For large inputs set `background=true`, wait for the ticket, then check `list_assets`. [Supported audio and media limits](video.md#soundtrack-and-media-batches).
2. To put the first recording into a blank timeline use `edit_audio(action="place",asset=songId,frame=f,start=0)`. This creates the initial scene and returns its new audio group. Requery before adding a scene. The first standalone recording placed in Main becomes the guide when no guide is pinned.
3. For a second recording use `edit_audio(action="place",asset=clickId,frame=f,start=72,sourceIn=12,duration=24)`. This plays 0.4 s from 0.2 s into the file. Check the resulting bounds. An automatic timeline can grow. A fixed scene can limit the usable range.
4. To show a different Main audio clip in children use `edit_audio(action="guide",frame=f,group=music,enabled=true)`. False unpins it and keeps its sound. The pinned waveform follows trim, speed, direction and loops. **Animate from soundtrack** samples this clip before its gain, pan, fades or mute. To drive animation from an isolated voice, pin that recording, mute it if it duplicates the mix and restore the prior guide afterwards.
5. `set_soundtrack(mode="keep",asset=id)` replaces the guide recording at zero. It resets the source timing. Check the song offset and end first. `fit` asks to match project length where safe. Omitting the asset removes that clip. For new music alongside existing music, place another layer instead.

## Volume, balance and mute

A recording, a video with sound and a placed scene expose `.gainDb`, `.pan` and `.mute`. Use `list_properties(group=id)` to confirm units and locks. 0 dB is unity, −80 is silence, +18 is the upper limit. Pan is stereo balance from −100 to +100. Mute uses 0 or 1. Use `edit_track(action="static",channel=g+".gainDb",value=-6)` for an unkeyed level. A static change leaves no keys. Stage a dip under a phrase with `propose_keys` using the actual returned ID and measured ticks. For example, in an untrimmed clip starting at zero, hold the original level through tick 90, dip 6 dB, hold through the end of the word and return.

```json
{
  "title": "Leave room for the voice",
  "keys": [
    {"channel":"GROUP.gainDb","frame":0,"value":0},
    {"channel":"GROUP.gainDb","frame":90,"value":0},
    {"channel":"GROUP.gainDb","frame":102,"value":-6},
    {"channel":"GROUP.gainDb","frame":154,"value":-6},
    {"channel":"GROUP.gainDb","frame":173,"value":0}
  ]
}
```

Substitute the actual group, add the reviewed revision and preserve the prior value outside the phrase. Check the take and existing curves before `apply_draft(action="keep")`. A gain change on the parent clip affects just that placement. Changes to a recording inside the source affect every instance.

`edit_audio(action="solo",group=g,frame=f,enabled=true)` isolates its path. Multiple solos can play together. Solo affects delivery too. Check for existing solos and restore them after testing. Use `edit_audio(action="clear_solos",frame=f)` only to clear them all.

## Separate, link and cut

| Human intent | MCP command |
|---|---|
| Listen to another embedded track | Read `list_assets.assets[].streams` for names and formats. `edit_audio(action="stream",frame=f,group=video,stream=1)` chooses the second stream. The UI counts from 1, MCP from 0. |
| Use just the sound of a video | `edit_audio(action="place",frame=f,asset=videoId,stream=1,start=30)` adds a recording. If the picture is already playing that stream, detach its audio instead. |
| Edit video sound separately | `edit_audio(action="detach",frame=f,group=video)` routes the selected stream to a new waveform and disables the original. For a nested placement this creates a live reference to its source mix. The child stays editable. |
| Separate a game and microphone | `edit_audio(action="extract_all",frame=f,group=video,linked=true)` returns one group per stream in `members`. Inspect each. If the source includes a combined program track, mute it before summing the isolated streams. |
| Move sound with a picture | `edit_audio(action="link",frame=f,group=picture,members=[mic,room])` links existing recordings, preserving offsets. Move, trim, split and deletion affect linked items. `unlink` with an audio group releases that recording. On the picture it releases the whole set. |
| Re-enable the original mix | `edit_audio(action="restore",frame=f,group=picture)` keeps detached layers. Avoid doubling the recording. |

Use `linked=true` with detach or extract to preserve joint timing. Otherwise they create independent clips. Moving an independent waveform for a J-cut leaves the picture alone. `edit_audio(action="move",group=g,frame=f,start=70)` shifts the clip and its keys. `trim` needs both start and duration and changes which part you hear. `split` cuts at f. `reset` returns to the full source as far as the scene permits. `timing` sets start, duration, mediaIn, signed speed and repeat. `speed`, `reverse` and `loop` (repeat boolean) work on independent file clips. Rate changes also change pitch. Live scene mixes use whole ticks at 1×. Unlink recordings before changing their speed independently.

## Independent audio transitions

Use **Effects → Audio** or the white upper waveform handles. A picture cut can have a short sound blend while the picture stays sharp. With MCP use `set_audio_transition` with the current project frame. Pass an independent audio layer, a video or an audible scene placement. No separate visual transition is needed.

| Gesture | Command |
|---|---|
| Fade in over 0.2 s | `set_audio_transition(frame=f,incoming=a,kind="smooth",duration=12)` |
| Leave a long quiet tail | `set_audio_transition(frame=f,outgoing=a,kind="exponential",duration=48)` |
| Blend two sounds over half a second | `set_audio_transition(frame=f,outgoing=a,incoming=b,kind="power",duration=30,align=0)` |
| Remove just that join | `set_audio_transition(frame=f,outgoing=a,incoming=b,kind="cut")` |

- The available curves are `power` (equal power), `linear`, `smooth`, `exponential`, `fast` and `dip` (two clips only). Choose linear for correlated copies. Check peaks when mixing similar sources with equal power.
- Use a pair in the same scene, in chronological order, touching or overlapping. A clip has one transition per edge. Setting a new one replaces the previous one at that edge. Choose −1 to end at the cut, 0 to center it or +1 to begin there. The audio available on each side limits the result.
- On a cut, Studio borrows sound outside the trims. If neither side has any, the GUI offers a dip or moving an independent incoming clip earlier. MCP preserves sync by default. Read `list_audio.transitions` for `requested`, effective `duration`, `start`, `dip` and `fallback`. A true overlap via `overlap=true` moves the incoming recording and its keys. Use it only when moving that recording is appropriate. Removing the transition leaves the new placement in place.
- Check both sides of every trimmed join. Moving clips apart clears a join. Re-query the two clip IDs after splitting, nesting or detaching.

## Deliver

Preview a short range across a join. Verify solos, levels, missing streams and the guide position. `render_range(first=a,last=b)` exports the picture plus a stereo AAC mix when the range has audio. Use `stems=true` to add a folder with the 48 kHz stereo float WAV mix and time-aligned WAVs per placed source through the complete parent gain and fade path. Check `job_status` to completion and read `output`, `stemCount` and `stemsPath`. Read `audioPeakDbfs`, `audioPeakFrame` and `audioOver` for the stereo mix before AAC. The frame uses the export timeline’s absolute edit ticks even for a subrange. A placement path uses the outer timeline’s mix. A source ID uses its own clock and mix. See [export scope](video.md#export-scope). If the peak exceeds 0 dBFS, point out the affected time and check the overlapping clips before changing an approved master. Reused scene placements produce separate passes. A muted pass can be silent, and solo limits the exported sources. Every WAV starts at the range in point. For a reconstruction, sum the individual WAVs at unity and compare against the stereo WAV before AAC compression. Adding the mix file to its own stems doubles the sound.
