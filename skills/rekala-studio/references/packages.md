# Reuse Scenes, Sets and media across projects

A `.rekalapackage` is an editable snapshot. Use it to move a title animation, a shared room or several shots together. A package preserves shared references **inside** the copy. Editing the source project later has no effect on the destination. Within one project, keep using linked Scene and Set placements instead. For an agent-authored change, use [version 2 JSON](declarative.md). Let Studio write and validate the archive.

## Export through MCP

1. Confirm the source project, playback state and revision with `get_context`. Pause and finish outstanding edits first. If a proposal is pending, preserve it until the artist decides what to keep. Read the live IDs from `read_project`. A source ID identifies the entire Scene or Set, including the parts outside a trimmed placement.
2. Inspect the selection. The two arrays accept source IDs and extra asset IDs. Omit empty arrays. Supply at least one item. The JSON below illustrates the tool arguments. Substitute the actual revision and IDs.
3. Read `contents.sources`, `contents.assets` and `bytes`. `required` marks dependencies, `usedBy` lists their direct owners. Check for private or oversized media. Look for installed fonts in `systemFonts` and review `pythonRequiresApproval`.
4. Send the same selection to `export_package` with `action="export"` and a fresh filename. Keep the inspected revision. Export reads the current edit and changes no layers.

```json
{"action":"inspect","revision":17,"sources":["sceneId","setId"],"assets":["extraImageId"]}
```

```json
{"action":"export","revision":17,"sources":["sceneId","setId"],"assets":["extraImageId"],"name":"Station evening"}
```

Poll `package_status(ticket=reply.ticket)` while `state` is `working` or `waiting`. Back off between checks. A pending edit can delay installation. On `done`, `path` points to `Exports/Station evening.rekalapackage` under the open project. MCP never overwrites an export. To stop the current transfer, call `cancel_package` with its ticket and the current revision.

## Import through MCP

1. Connect to the **destination** and confirm it with `get_context`. With permission to use both folders, copy just the finished package into the destination folder, for example `Incoming/Station evening.rekalapackage`. A user can instead choose a file anywhere through **File → Import package**.
2. Run `import_package` with the first arguments below. Use the returned package IDs to inspect or import a subset. Leave both lists out to keep everything.
3. Use `digest` from inspection and the same revision to import. If either changes, inspect again. Poll the returned ticket as above.
4. On `done`, use `sources` and `assets` to map old IDs to new ones. `names` gives the destination names. Read the live project again before placing any imported layer. The first Scene can become the main Scene of an empty project. Existing cuts stay in place.
5. Use `review_scene` or `review_set` on the imported source, then check it in its new shot. Verify timing, framing, fonts and audio. The complete import is one undo step. Save separately when requested.

```json
{"action":"inspect","revision":3,"path":"Incoming/Station evening.rekalapackage"}
```

```json
{"action":"import","revision":3,"path":"Incoming/Station evening.rekalapackage","sources":["setId"],"digest":"replace-with-inspection-digest"}
```

## What travels

Nested Scenes and Sets, layers, [puppet pins](puppet.md), keys, effects, transitions and referenced project assets travel together. A reused source has one copy inside each import. Name collisions get a suffix. Studio can reuse matching media already present in the destination. Assets include the original files, even for trimmed clips. Exclude unrelated and private media.

An installed font is a machine dependency. Use an imported font file when the project needs to travel and the artist is allowed to share it. Add assets loaded dynamically by a script explicitly. A package cannot discover arbitrary file access, install Python libraries or guarantee the same external paths. Check paths after import. Imported Python stays disabled pending human review. Never approve or run it on the artist's behalf.

For an example, [download Wildflowers](https://www.rekala.app/docs/downloads/Wildflowers.rekalapackage) and import it into a test project. Open the imported **Sway** Scene, inspect **Dancing daisies** and review ticks 0, 45 and 105.
