# Add an icon

1. Save a transparent square PNG here. Use a unique Rust name such as `SafeArea.png`. Start with an uppercase ASCII letter and use only letters and digits. The image can be 16 to 1024 pixels wide. Leave a little space around the drawing.
2. Run `.\studio.ps1 run --locked -p rekala-ui --example gallery` from the repository root. Search for the icon and inspect it in both themes. Clicking the icon copies `Icon::SafeArea`.
3. Use it in a control and commit the PNG with the code. The [build script](../build.rs) packs the alpha channel at 16, 18 and 40 pixels. Rekala Studio supplies the color. Generated files stay in Cargo's output directory.

The original glyphs use the hand-tuned sheets under [assets](../../../assets). Adding an icon here preserves those pixels. Refer to glyphs by name. The atlas index is internal and may change between builds.
