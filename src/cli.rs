// SPDX-License-Identifier: MPL-2.0
//! Interpret arguments without touching the filesystem or starting the GPU.
//! Debug exercises are selected here and executed only after parsing succeeds.
use crate::desktop;
use anyhow::{Context, Result, bail};
use std::path::PathBuf;

pub(crate) enum Request {
    Launch(Box<desktop::Launch>),
    Print(&'static str),
    #[cfg(debug_assertions)]
    AudioProbe {
        project: PathBuf,
        log: PathBuf,
        frame: i32,
    },
}

fn project(launch: &mut desktop::Launch, path: PathBuf, create: bool) -> Result<()> {
    if launch.file.is_some() {
        bail!("Choose only one project to open or create")
    }
    launch.file = Some(path);
    launch.create = create;
    Ok(())
}

fn camera_point(value: &str) -> Result<glam::Vec3> {
    let coords = value
        .split(',')
        .map(str::parse)
        .collect::<Result<Vec<f32>, _>>()?;
    let [x, y, z] = coords[..] else {
        bail!("Pass camera coordinates as x,y,z")
    };
    let v = glam::Vec3::new(x, y, z);
    if !v.is_finite() {
        bail!("Use finite camera coordinates")
    }
    Ok(v)
}

pub(crate) fn parse(mut args: impl Iterator<Item = String>) -> Result<Request> {
    let mut launch = desktop::Launch::default();
    #[cfg(debug_assertions)]
    let mut audio_probe = None;
    while let Some(arg) = args.next() {
        let mut read = || {
            args.next()
                .with_context(|| format!("Expected a value after {arg}"))
        };
        match arg.as_str() {
            "--mcp" | "-connect" => launch.mcp = true,
            "--new-project" | "-newProject" => project(&mut launch, read()?.into(), true)?,
            #[cfg(debug_assertions)]
            "--check-desktop" => launch.exercise = Some(read()?.into()),
            #[cfg(debug_assertions)]
            "--check-window" => {
                launch.exercise = Some(read()?.into());
                launch.native_case = Some(read()?);
            }
            #[cfg(debug_assertions)]
            "--check-layout" => {
                launch.exercise = Some(read()?.into());
                launch.layout = true;
            }
            #[cfg(debug_assertions)]
            "--check-film" => launch.exercise_media = Some(read()?.into()),
            #[cfg(debug_assertions)]
            "-batchmode" => launch.test_session = true,
            #[cfg(debug_assertions)]
            "-logFile" => {
                let log = read()?;
                launch.finish = Some(format!("{log}.finish").into());
                launch.profile_log = Some(log.into());
            }
            #[cfg(debug_assertions)]
            "-studioAudioProbe" => {
                audio_probe = Some(read()?.parse::<i32>()?);
            }
            #[cfg(debug_assertions)]
            "-studioProfile" => {
                launch.frame = read()?.parse()?;
                if launch.benchmark == 0 {
                    launch.benchmark = 180;
                }
            }
            #[cfg(debug_assertions)]
            "-studioTraverse" => launch.benchmark = read()?.parse()?,
            #[cfg(debug_assertions)]
            "-studioQuality" => {
                launch.quality = Some(serde_json::from_value(serde_json::Value::String(
                    read()?.to_lowercase(),
                ))?)
            }
            #[cfg(debug_assertions)]
            "-studioRolling" => launch.rolling = Some(read()? == "1"),
            #[cfg(debug_assertions)]
            "-studioView" => launch.world = read()? == "scene",
            #[cfg(debug_assertions)]
            "-studioWarmTicks" => launch.warm_ticks = read()?.parse::<i32>()?.clamp(0, 180),
            #[cfg(debug_assertions)]
            "--no-hw-decode" => launch.software_decode = true,
            "--stress-resize" => launch.stress_resize = true,
            #[cfg(debug_assertions)]
            "-force-d3d11" => { /* Unity-only flag. wgpu uses the selected native backend. */ }
            #[cfg(debug_assertions)]
            "-noRecent" => {}
            // Only accept legacy launcher arguments. Hashes can never authorize scripts.
            #[cfg(debug_assertions)]
            "-reviewedLooks" => {
                let _ = read()?;
            }
            #[cfg(debug_assertions)]
            "-screen-fullscreen" => {
                let _ = read()?;
            }
            #[cfg(debug_assertions)]
            "--profile-preview" => launch.benchmark = read()?.parse()?,
            #[cfg(debug_assertions)]
            "--test-session" => {
                launch.test_session = true;
                launch.mcp = true;
            }
            "--project" | "-project" => project(&mut launch, read()?.into(), false)?,
            "--scene" => launch.scene = Some(read()?),
            "--world" => launch.world = true,
            "--eye" => launch.eye = Some(camera_point(&read()?)?),
            "--aim" => launch.aim = Some(camera_point(&read()?)?),
            "--frame" => launch.frame = read()?.parse()?,
            "--select" => launch.select = Some(read()?),
            "--tab" => launch.tab = Some(read()?),
            "--inspect" => launch.inspect = Some(read()?),
            "--screenshot" => launch.shot = Some(read()?.into()),
            "--exit-after-capture" => launch.exit_after = true,
            "-studioTheme" => {
                launch.light = match read()?.as_str() {
                    "light" => true,
                    "dark" => false,
                    _ => bail!("Use light or dark"),
                }
            }
            "--light" => launch.light = true,
            "--width" | "-screen-width" => launch.width = read()?.parse()?,
            "--height" | "-screen-height" => launch.height = read()?.parse()?,

            "--version" => {
                return Ok(Request::Print(concat!(
                    "Rekala Studio ",
                    env!("CARGO_PKG_VERSION")
                )));
            }
            "--help" | "-h" => {
                return Ok(Request::Print(
                    "Rekala Studio [project folder | --new-project folder] [--mcp] [--scene NAME] [--frame TICK] [--select LAYER] [--world] [--screenshot FILE]",
                ));
            }
            _ if !arg.starts_with('-') => project(&mut launch, arg.into(), false)?,
            _ => bail!("Unknown option {arg}"),
        }
    }
    #[cfg(debug_assertions)]
    if let Some(frame) = audio_probe {
        return Ok(Request::AudioProbe {
            project: launch.file.context("Choose a project for the audio check")?,
            log: launch
                .profile_log
                .context("Specify a new log file for the audio check")?,
            frame,
        });
    }
    Ok(Request::Launch(Box::new(launch)))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(args: &[&str]) -> Result<Request> {
        parse(args.iter().map(|s| s.to_string()))
    }
    #[test]
    fn conflicting_targets_and_invalid_positions_are_rejected() {
        for args in [
            &["--frame"][..],
            &["--eye", "NaN,1,0"],
            &["--aim", "1,2"],
            &["--new-project", "a", "--project", "b"],
            &["a", "--new-project", "b"],
        ] {
            assert!(request(args).is_err());
        }
    }
    #[test]
    fn a_folder_can_open_in_a_specific_view_without_automation() -> Result<()> {
        let Request::Launch(launch) = request(&[
            "Sample project 東京",
            "--scene",
            "Shot 1",
            "--frame",
            "55",
            "--world",
            "--eye",
            "1,-2,3",
        ])?
        else {
            bail!("Expected a launch request")
        };
        assert_eq!(launch.file, Some(PathBuf::from("Sample project 東京")));
        assert_eq!(launch.scene.as_deref(), Some("Shot 1"));
        assert_eq!(launch.frame, 55);
        assert_eq!(launch.eye, Some(glam::Vec3::new(1., -2., 3.)));
        assert!(launch.world && !launch.create && !launch.mcp);
        Ok(())
    }
}
