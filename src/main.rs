// SPDX-License-Identifier: MPL-2.0
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod cli;
mod desktop;
use anyhow::Result;
#[cfg(debug_assertions)]
use anyhow::{Context, bail};
fn main() -> Result<()> {
    #[cfg(debug_assertions)]
    if let Some(log) = std::env::args_os().skip_while(|arg| arg != "-logFile").nth(1)
        && let Ok(file) = std::fs::OpenOptions::new()
            .append(true)
            .create_new(true)
            .open(log)
    {
        use std::io::Write;
        let mut handle = &file;
        writeln!(handle, "Launching Rekala Studio {}", env!("CARGO_PKG_VERSION"))?;
        let errors = file.try_clone()?;
        let next = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            let _ = writeln!(&errors, "{info}");
            next(info);
        }));
        let result = run();
        if let Err(e) = &result {
            let _ = writeln!(handle, "Startup: {e:#}");
        } else {
            let _ = writeln!(handle, "Session complete");
        }
        return result;
    }
    let result = run();
    #[cfg(all(windows, not(debug_assertions)))]
    if let Err(e) = &result
        && !std::env::args_os().any(|a| {
            matches!(
                a.to_str(),
                Some("--test-session" | "-batchmode" | "--mcp" | "-connect" | "--exit" | "--screenshot")
            )
        })
    {
        // A windowed Windows application does not inherit a visible terminal.
        // Initialization can fail before the first GUI frame, including when no
        // suitable GPU is present. Never leave a modal over an unattended job.
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("Rekala Studio could not start")
            .set_description(format!("{e:#}"))
            .show();
    }
    result
}

fn run() -> Result<()> {
    let args = std::env::args_os()
        .skip(1)
        .map(|arg| {
            arg.into_string()
                .map_err(|_| anyhow::anyhow!("A command line argument is not valid Unicode"))
        })
        .collect::<Result<Vec<_>>>()?;
    match cli::parse(args.into_iter())? {
        cli::Request::Launch(launch) => launch_app(*launch),
        cli::Request::Print(message) => {
            println!("{message}");
            Ok(())
        }
        #[cfg(debug_assertions)]
        cli::Request::AudioProbe { project, log, frame } => desktop::probe_audio(&project, &log, frame),
    }
}

fn launch_app(launch: desktop::Launch) -> Result<()> {
    #[cfg(debug_assertions)]
    if let Some(dir) = launch.exercise.clone() {
        std::fs::create_dir(&dir).context("Choose a fresh folder for the desktop tests")?;
        let case = launch.native_case.clone();
        if let Some(mode) = case.as_deref()
            && !matches!(mode, "clean" | "save" | "discard" | "folders" | "resize")
        {
            bail!("Unknown window exercise")
        }
        let (width, height, name) = if launch.layout {
            (1536, 960, "Blank")
        } else {
            (1440, 900, "Desktop check")
        };
        let test = desktop::Launch {
            width,
            height,
            layout: launch.layout,
            light: launch.light,
            exercise: Some(dir.clone()),
            exercise_media: launch.exercise_media,
            native_case: case.clone(),
            file: Some(dir.join(name)),
            create: true,
            test_session: true,
            ..Default::default()
        };
        desktop::start(test)?;
        if case.as_deref().is_some_and(|mode| mode != "folders") && !dir.join("failed.txt").exists() {
            return Ok(());
        }
        if !dir.join("passed.txt").is_file() {
            bail!("Desktop exercise failed. Inspect {}", dir.display())
        }
        return Ok(());
    }
    desktop::start(launch)
}
