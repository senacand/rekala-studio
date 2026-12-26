// SPDX-License-Identifier: MPL-2.0
//! Exercise the same packer used by build.rs across both row boundaries.
#[path = "../build/atlas.rs"]
mod atlas;
#[path = "../src/grid.rs"]
mod grid;
use grid::*;
use std::{error::Error, path::Path};

#[test]
fn additional_icons_extend_both_sheets_without_shifting_existing_artwork() -> Result<(), Box<dyn Error>> {
    let original = include_str!("../../../assets/icons.txt").split(',').count();
    let path = Path::new("../../assets");
    let mut sheets = atlas::Sheets::new(path, original)?;
    let large = sheets.large.clone();
    let native = sheets.native.clone();
    let end = original.next_multiple_of(COLS) + 1;
    for i in original..end {
        sheets.add(i, &path.join("icon.png"))?;
    }
    for (before, after, tile, copies) in [
        (large, sheets.large, LARGE, 1),
        (native, sheets.native, SMALL, SIZES.len()),
    ] {
        let stride = COLS * tile;
        assert_eq!(after.len(), (end * copies).div_ceil(COLS) * stride * tile);
        for i in 0..end * copies {
            let first = (i / COLS) * tile * stride + (i % COLS) * tile;
            let mut ink = false;
            for y in 0..tile {
                let x = first + y * stride;
                let pixels = &after[x..x + tile];
                if i < original * copies {
                    assert_eq!(&before[x..x + tile], pixels);
                }
                ink |= pixels.iter().any(|v| *v != 0);
            }
            assert!(ink, "Blank icon {i} in {tile}px atlas");
        }
    }
    assert!(atlas::Sheets::new(path, original + COLS).is_err());
    assert!(
        atlas::Sheets::new(path, original)?
            .add(original, &path.join("Rekala-Studio.png"))
            .is_err()
    );
    Ok(())
}
