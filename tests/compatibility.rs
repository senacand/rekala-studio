// SPDX-License-Identifier: MPL-2.0
//! File conventions apply equally to the native editor, headless tools and packages.
use anyhow::Result;
use rekala_studio::{
    extensions,
    media::{self, formats},
    model::{Catalog, Project},
    packages,
    project_io::{project_choices, project_file, project_new},
};
use std::fs;

#[test]
fn opening_then_saving_does_not_fork_an_old_project() -> Result<()> {
    let temporary = tempfile::tempdir()?;
    let (new, _) = project_new(temporary.path(), "Cut", &Catalog::load()?)?;
    let dir = temporary.path().join("Cut");
    let old = dir.join("Cut.MVSTUDIO");
    assert_eq!(new, dir.join("Cut.rekala"));
    fs::rename(&new, &old)?;
    let before = fs::read(&old)?;
    let (mut project, _) = Project::open(&project_file(&dir)?)?;
    project.title = "Changed".into();
    project.save(&old, 2)?;
    assert_eq!(fs::read(old.with_added_extension("bak"))?, before);
    assert!(!new.exists());
    assert_eq!(Project::open(&project_file(&dir)?)?.0.title, "Changed");
    assert_eq!(project_choices(&dir)?.len(), 1);
    fs::copy(&old, &new)?;
    assert_eq!(project_choices(&dir)?.len(), 2);
    assert!(project_file(&dir).is_err());
    assert_eq!(project_file(&new)?, new.canonicalize()?);
    Ok(())
}

#[test]
fn legacy_headers_and_extensions_are_accepted_without_running_code() -> Result<()> {
    let temporary = tempfile::tempdir()?;
    let source = include_str!("../sdk/looks/2d.rekalalook");
    for ext in formats::LOOK.extensions() {
        for prefix in ["// rekala:", "// mvstudio:"] {
            let path = temporary.path().join(format!("Draw.{ext}"));
            fs::write(&path, source.replace("// rekala:", prefix))?;
            let asset = media::analyze(&path)?;
            assert_eq!(asset["kind"], "script");
            assert_eq!(asset["gpu"], true);
            assert!(formats::is_source(&path));
        }
    }
    let file = temporary.path().join("Object.py");
    fs::write(
        &file,
        "# mvstudio: {\"kind\":\"2d\"}\nraise RuntimeError('inspection ran the script')\n",
    )?;
    let info = extensions::metadata(&file)?;
    assert_ne!(info["gpu"], true);
    assert!(formats::is_source(&file));
    assert!(!formats::is_source("Looks/A.mvlook.exe"));
    assert!(!formats::is_source("Looks/A.rekalalook.txt"));
    Ok(())
}

#[test]
fn package_names_do_not_accumulate_extensions() -> Result<()> {
    for name in ["Cut", "Cut.mvpackage", "Cut.rekalaPACKAGE"] {
        assert_eq!(packages::package_name(name)?, "Cut.rekalapackage");
    }
    assert!(packages::package_name("../Cut.mvpackage").is_err());
    assert!(formats::SCENE.matches("Demo.MVSCENE"));
    assert!(formats::SCENE.matches("Demo.rekalascene"));
    assert!(!formats::SCENE.matches("Demo.mvscene.bak"));
    Ok(())
}

#[test]
fn font_picker_lists_current_formats_and_import_accepts_existing_files() {
    let offered = formats::font_picker_extensions();
    assert_eq!(offered, ["ttf", "otf", "ttc", "rekalafont", "fnt"]);
    for ext in offered {
        assert!(formats::is_font_input(format!("Font.{ext}")));
    }
    assert!(formats::is_font_input("Font.MVFONT"));
    assert!(!formats::is_font_input("Font.mvfont.exe"));
    assert!(!formats::is_font_input("Image.png"));
}
