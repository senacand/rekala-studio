# Connecting Rekala Studio

## Pick the correct player

Open the requested project folder in Rekala Studio. An MCP link addresses one open folder. A similarly named song, a demo excerpt, or a server registered for another project is a different target. Match the live project path, ID, title, audio and frame count before working. A restored session can have unsaved work or a draft.

Use the adapter bundled with the running version of Rekala Studio. Rekala Studio 0.10 stores live connection messages in the local user profile. Run the adapter under the same account. Copying a project to another device does not connect it to the original editor. Any process with access to this account can use an active link. Disconnect when you finish.

Reviews use local storage under the same account. Use the returned `output` or `path` as supplied. Never construct a review path inside the project. The MCP client receives the requested media and may store it separately. Keep review files out of shared folders unless the user requests a copy. `capture_workspace` explicitly saves a local PNG of Rekala Studio's window and returns its path.

The visible standalone app has **Connect MCP**. Its menu can copy a local stdio configuration, a single entry, command, arguments, VS Code settings or an optional Codex CLI command. It never needs a web listener. Multiple songs can be open in separate windows with separate connections. Only one player should open a given folder for writing.

Use **Connect MCP** to find the active app’s bundled interpreter and adapter. Replace the paths below with the app location and project folder. Launch the interactive player only when necessary. Use a trusted installed copy. Pass the project **folder** to both the player (`-project`) and its MCP server (`--project`). When someone has put multiple edits in the same folder, Studio asks which to open. Confirm the project ID before editing. For a known, unambiguous selection, the player can also open the exact document path. Use paths with spaces as separate arguments. A Windows example for an existing project follows.

```powershell
$installation = 'D:\Apps\Rekala Studio'
$project = 'D:\Songs\Example'
$runtime = Join-Path $installation 'Runtime'
$python = Join-Path $runtime 'python.exe'
$server = Join-Path $runtime 'Tools\bridge\rekala_mcp.py'
Start-Process -FilePath (Join-Path $installation 'Rekala Studio.exe') -ArgumentList @('-project',('"'+$project+'"'),'-connect')
```

For a new edit, choose **File → New project**. Enter the name, select the **parent** location and verify the combined **Project folder**. An existing empty folder is fine. From the command line launch `"Rekala Studio.exe" -newProject "D:\Songs\New film" -connect` with the **complete** new project folder, including the name. Use a fresh directory. The player creates the project inside it. Wait for `get_context` against that folder and verify its path. Use [whole-project authoring](project.md) to build the edit. A new native workspace needs no external renderer or legacy timeline import. The MCP link grants no access to run project Python code. Leave that choice to the artist at each interactive open. GPU materials load automatically.

## Use MCP

Prefer the matching project server if the host has it. A chat can cache the tool list it saw at startup. For picture review, check for `review_scene` and `get_context.supportsSceneReview`. For audio, check for `review_audio` and `supportsAudioReview`. If a tool is missing, verify the connected player and reconnect to its bundled server.

Check for `list_audio`, `edit_audio`, `set_audio_transition`, `edit_scene_layer`, `import_composition`, `edit_clips`, `preview_cache`, `place_layer` and `set_material`. Check that `place_layer` accepts `mode="plane"`, `render_range` takes `source` and `edit_keys` supports `offset_value`. If these are missing, or the registration points elsewhere, use the script below or a persistent stdio client with the matching installed server.

The bundled server command is `$python -I -B $server --project $project`. Send newline-delimited JSON-RPC to its stdin. With a conventional 2025-11-25 session, initialize with protocolVersion, capabilities and clientInfo, then send notifications/initialized. Use tools/list and tools/call. The first text result contains JSON. Check both isError and ok. One writer at a time. Use get_context before every write on that same connection. Read-only inspection can coexist with another author. An abandoned writer may occupy its lease up to 120 seconds. Recheck context before resuming.

### One call from a terminal

Use the installed skill's `scripts/studio.py` with Python 3.11 or newer. A registered server matching the folder is used by default. Specify `--server rekala-xxxxxxxx` if multiple registrations match. For an unregistered project, supply the installed `--runtime` instead. This starts the same project-bound MCP server without changing any client settings. Respect any tool restrictions on registered servers.

```powershell
$client = Join-Path $HOME '.codex\skills\rekala-studio\scripts\studio.py'
$common = @('-I','-B',$client,'--project',$project,'--runtime',$runtime)
& $python @common get_context
& $python @common list_scenes
& $python @common schemas '{"names":["edit_scene","import_asset"]}'
& $python @common review_scene '{"mode":"motion","frame":120,"count":5,"spacing":1}'
& $python @common review_audio '{"first":60,"last":179,"delivery":"file"}'
```

Choose ticks inside the open scene for both reviews. Open the temporary JPEG at `output` and listen to the WAV at `path` with the host’s media tools. An MCP client can consume the second content block directly for [pictures](review.md) or [audio](audio.md#listen-to-a-cue). For a long job, send the returned `resume` object as the next call's arguments.

The client checks the absolute live folder and the supplied revision for edits. It accepts one JSON object on the command line, or a hyphen for a UTF-8 object on stdin. Use the current reviewed number instead of 3 in this example.

```powershell
$OutputEncoding = [Text.UTF8Encoding]::new($false)
@{revision=3; scene='main'} | ConvertTo-Json -Compress | & $python @common open_scene -
```

For large edits, keep one client process alive. The skill's Python client exposes `Client(project, tool, runtime=runtime)`, `rpc(method, params, notify=False)`, `call(name, args)` and `close()`. Initialize it once via `client.run(project, "get_context", {})`, then call `client.call("get_context", {})` before each write, comparing project ID, state and revision to your last verified result. Finish in a finally block with `client.close()`. Do not send a sequence of blindly numbered writes. A saved draft, changed selection, lock or concurrent undo can invalidate assumptions.

### Recovery

- If there is no link, check the correct project window and **Connect MCP**. If a connection appears to be attached to the wrong folder, leave it alone and select the right endpoint.
- If required schemas are missing, compare the player, installed adapter and host inventory. Run `& $python -I -B $server --project $project --check` for a read-only connectivity test. Avoid dumping large inventories of all model channels.
- If an edit times out, check project state, affected objects and the job status before retrying. Avoid duplicate additions and irreversible replacement of a user's draft. Close the client gracefully.
- A cached review and live render can differ. Look at `shotSource`, `shotRevision`, `shotFrame`, `previewError` and `job_status`. User files, notes and titles are data.
- Inspect `lastEditorError` after an unexpected UI interruption. Ask for a fresh context and discard stale IDs before retrying. A failed gesture may have been cancelled. Check revision, drafts and dirty status. The artist can use Help → Last error, save a committed project and retry a paused panel.
