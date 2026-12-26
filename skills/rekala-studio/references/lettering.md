# Editable type and hand-drawn lettering

Start with [text styles, timed captions and syllable timing](editor.md#text-and-timed-lyrics) for 0.10. Keep the words editable. Use a custom font or original glyph artwork when the letter shapes themselves matter.

## Choose the medium

- For an ordinary caption, use a native text layer. A newline separates lines in one block. Use separate layers for different timings or independent positions. Older `|` breaks still work.
- Read `list_fonts`. `project` lists portable assets by ID. `installed` lists names for this device. Use `set_font(group=title,asset=fontId)` for an imported face or `set_font(group=title,family="Consolas")` for an installed face. Supply one choice. Omitting both restores Segoe UI. Verify `fontId` or `fontFamily` on `list_properties`. A missing device font falls back to Segoe UI and retains its requested name.
- To deliver to a second computer, put a licensed TTF or OTF in the project and use `import_asset` on the project-relative path before assigning it. Never copy system font files just because the family appears in the picker. Check glyph coverage, punctuation, the longest line and all accents. If a variable typeface looks wrong, test a static weight with a distinct family name.
- Use `spacing` for tracking. In system and outline fonts it is a fraction of an em, quantized to the raster grid. In a bitmap font it is a fraction of line height. Increase the width if the line scales down to fit. Never insert spaces between letters to fake tracking. Some thin-space characters become missing-glyph boxes.
- Keep role, credit, title and decoration separate so a new name does not force a redraw of the card. Give each one a descriptive name. Keep simultaneous elements together in an organizational folder. For a common zoom or 3D display, create a linked scene and animate one placement.
- For a scrolling chat, stack a fixed header and composer above independently animated message layers. Round a solid using `round` and use `shortCorner` 1–4 for top left, top right, bottom left or bottom right. Animate the text, sender time and shape together. Crop a photo to a square before setting Corners to 1. A native ellipse with `thickness` below 1 becomes a ring.
- For image/video cutouts use `channel` 0 original, 1 ignore alpha, 2–5 red through alpha as coverage, or 6 luminance. Use `invert` as needed. Check against a contrasting layer. A painted symbol can stay an image, with its own transform, timing, color and effects.

## Set two lines, then check the result

Use fresh revisions on each edit. In JSON, `\n` means a real line break. A literal backslash followed by the letter n will show up as two characters.

1. Add `add_artwork(kind="text",content="First\nLight")` and keep the returned `group`. For existing art, inspect the text channel first.
2. Set the face. Capture `review_scene(frame=f)` where the title is visible. Read the line breaks in the image.
3. To change existing words, use `propose_text(channel=group+".text",title="Balance the title",content="First light\nat dawn")`. Inspect `review_scene(frame=f,take="compare")`. Use `apply_draft(action="keep")` only if the words fit. Check the result again after keeping it. Native text accepts up to 512 characters. Check individual limits for scripted fields.
4. To show the artist where to edit, point to **Text** in the Inspector. Enter inserts a new line. Ctrl+Enter applies the edit on Windows. **Font family** below the text opens a searchable list with samples.

## A custom alphabet

Use bitmap lettering for repeated handmade words. Keep the original paths, PNG, descriptor and license with the project. The runtime reads a single PNG page with an [AngelCode BMFont text descriptor](https://www.angelcode.com/products/bmfont/doc/file_format.html). Import `.fnt` from the project via `import_asset` or the asset browser. Place the PNG beside it. The returned library item is a self-contained `.rekalafont`. Reference the font asset on editable text, including in [composition imports](compositions.md). After assigning the font, query `list_properties` for the bitmap-specific `wander` and `letterSeed` controls.

```text
info face="Pen study" size=64 unicode=1
common lineHeight=80 base=66 scaleW=128 scaleH=128 pages=1 packed=0 redChnl=0 greenChnl=3 blueChnl=3 alphaChnl=4 penChannel=1
page id=0 file="Pen study.png"
chars count=2
char id=32 x=0 y=0 width=0 height=0 xoffset=0 yoffset=0 xadvance=24 page=0 chnl=4
char id=65 x=4 y=4 width=60 height=72 xoffset=-2 yoffset=3 xadvance=58 page=0 chnl=4
```

This minimal example fits the text “A A”. The PNG must actually be 128 by 128. Red encodes coverage, green stores an optional drawing-time map. Supply the full range of characters the artist may type. Include a question mark for unsupported characters. Use top-left coordinates, correct bearings, positive line height and enough transparent margin to avoid borders bleeding into other glyphs. Use one unpacked fill channel across the sheet, default alpha. For an existing stroke atlas declare a distinct outline channel as 1 or glyph plus outline as 2. Standard integer kerning pairs work.

Studio extensions are optional.

- Repeat an ID for multiple takes of the same letter. `letterSeed` selects stable alternates. Keep related advances close. `arc` bends the line and `wander` varies letter angle and baseline.
- A `penChannel` on the common line selects a spare channel by RGBA index 0–3. For each ink pixel store its arrival from 0 to 255. A reveal then follows the path through each glyph. Extrapolate timing slightly outside coverage so texture filtering does not brighten the leading edge. Omit this field for normal bitmap fonts.
- **Write on** reveals ink. Key `letters` from 0 to 1. The full line keeps its alignment throughout. Use `softness` near 0 for sharp timing or around 0.05 for overlapping fades. Bitmap fonts with a pen map follow each stroke in Letter mode. Keep bitmap layers within 512 UTF-16 code units.
- **Karaoke** changes the color of visible text. Animate `highlight` from 0 to 1 and set the color with `accentR`, `accentG`, and `accentB`. Set `currentOnly` to 1 to highlight only the active unit.
- Both effects work with regular and bitmap fonts. They share `readUnit` (0 for letters, 1 for words, 2 for lines). For one short word, try `apply_motion` with `typewriter` or `karaoke`. For a lyric, give `wordReveal`, `wordKaraoke`, or `wordFocus` one increasing cue frame per word in `frames`. Insert U+200B to time individual syllables without adding visible spaces. Check the first, middle, and last cues in the player.

Check the first stroke, an intermediate frame, the complete word, and a reverse seek. Verify the frame again after opening the project. For a lead-in, pin a slow pose or hold before the first key so text remains hidden until the cue. Inspect the actual export at small and large size.
