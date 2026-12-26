// SPDX-License-Identifier: MPL-2.0
//! Define media tools and input policy once, including for background decoders.
//! Only a debug build may use developer tools from an absolute PATH directory.
use super::process;
use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;
use std::{
    path::{Path, PathBuf},
    process::{Command, Stdio},
    time::Duration,
};

// Stable demuxer names, not extensions. Only self-contained clips are supported.
// In particular, playlists and file lists must not change what a project opens.
const DEMUXERS: &str = concat!(
    "mov,mp4,m4a,3gp,3g2,mj2,matroska,webm,avi,mxf,mpeg,mpegts,mpegtsraw,mpegvideo,m4v,",
    "flv,live_flv,asf,asf_o,ogg,dv,gif,apng,nut,rm,wtv,",
    "wav,w64,mp3,flac,aac,aiff,ac3,eac3,caf,au,amr,amrnb,amrwb"
);

const ENTRIES: &str = concat!(
    "format=format_name,duration:",
    "stream=index,codec_type,codec_name,pix_fmt,width,height,avg_frame_rate,r_frame_rate,",
    "duration,duration_ts,time_base,nb_frames,channels,sample_rate:",
    "stream_disposition=attached_pic:stream_tags=language,title:stream_side_data=rotation"
);

fn installed(bin: &str, app: &Path) -> Result<PathBuf> {
    let path = app.parent().context("Missing application folder")?.join(bin);
    ensure!(
        path.is_absolute() && path.symlink_metadata().is_ok_and(|md| md.is_file()),
        "Rekala Studio cannot find {bin} beside the app. Restore the complete installation."
    );
    Ok(path)
}

fn command(bin: &str) -> Result<Command> {
    let name = format!("{bin}{}", std::env::consts::EXE_SUFFIX);
    let installed = installed(&name, &std::env::current_exe()?);
    #[cfg(debug_assertions)]
    let installed = installed.or_else(|err| {
        std::env::split_paths(&std::env::var_os("PATH").unwrap_or_default())
            .filter(|p| p.is_absolute())
            .map(|p| p.join(&name))
            .find(|p| p.is_file())
            .ok_or(err)
    });
    let mut cmd = Command::new(installed?);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    cmd.stdin(Stdio::null());
    Ok(cmd)
}

fn local_input(cmd: &mut Command) {
    cmd.args([
        "-protocol_whitelist",
        "file",
        "-format_whitelist",
        DEMUXERS,
        "-max_streams",
        "256",
    ]);
}

/// For generated inputs and encoding. Use file_decoder for imported media.
pub fn ffmpeg() -> Result<Command> {
    let mut cmd = command("ffmpeg")?;
    cmd.args(["-hide_banner", "-loglevel", "error", "-nostdin"]);
    Ok(cmd)
}

pub fn file_decoder() -> Result<Command> {
    let mut cmd = ffmpeg()?;
    local_input(&mut cmd);
    Ok(cmd)
}

pub fn probe(file: &Path) -> Result<Value> {
    probe_with(file, || Ok(()))
}

pub(super) fn probe_with(file: &Path, poll: impl Fn() -> Result<()>) -> Result<Value> {
    let mut cmd = command("ffprobe")?;
    cmd.args(["-v", "error"]);
    local_input(&mut cmd);
    cmd.args(["-show_entries", ENTRIES, "-of", "json", "-i"])
        .arg(file);
    let out = process::capture(&mut cmd, 2 * 1024 * 1024, Duration::from_secs(30), poll)?;
    if !out.status.success() {
        bail!(
            "Cannot read {}. {}",
            file.display(),
            String::from_utf8_lossy(&out.stderr)
        );
    }
    Ok(serde_json::from_slice(&out.stdout)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_tools_have_absolute_paths_and_do_not_search() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let app = temp.path().join("Studio.exe");
        let tool = temp.path().join("ffprobe");
        assert!(installed("ffprobe", &app).is_err());
        std::fs::write(&tool, b"fixture")?;
        assert_eq!(installed("ffprobe", &app)?, tool);
        assert!(installed("ffprobe", Path::new("app")).is_err());
        Ok(())
    }
    #[test]
    fn file_inputs_are_limited_to_local_media() {
        let mut cmd = Command::new("unused");
        local_input(&mut cmd);
        let opts: Vec<_> = cmd.get_args().collect();
        assert!(opts.windows(2).any(|w| w == ["-protocol_whitelist", "file"]));
        assert!(opts.windows(2).any(|w| w == ["-format_whitelist", DEMUXERS]));
        for name in ["concat", "hls", "dash", "image2", "lavfi", "sdp"] {
            assert!(!DEMUXERS.split(',').any(|d| d == name));
        }
    }
}
