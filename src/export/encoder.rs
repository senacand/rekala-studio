// SPDX-License-Identifier: MPL-2.0
//! All video output options live here. The two-frame capability probe must
//! use the same codec flags and rate as an actual export.
use super::Spec;
use crate::{
    animation::Rate,
    media::{ffmpeg, process},
};
use anyhow::{Result, bail, ensure};
use std::{path::Path, process::Command, time::Duration};

pub(super) fn command(
    spec: &Spec,
    out: &Path,
    audio: Option<&Path>,
    encoder: &str,
    packed: bool,
) -> Result<Command> {
    let [w, h] = spec.size;
    let rate = Rate::from_code(spec.rate)?;
    let mut cmd = ffmpeg()?;
    device(&mut cmd, encoder);
    cmd.args([
        "-y",
        "-f",
        "rawvideo",
        "-pix_fmt",
        if packed { "nv12" } else { "rgba" },
        "-video_size",
        &format!("{w}x{h}"),
        "-framerate",
        &format!("{}/{}", rate.num, rate.den),
    ]);
    // NV12 has already been transformed and quantized on the GPU. Label
    // the raw input too, or FFmpeg can infer SD coefficients at small
    // output sizes and implicitly perform a second matrix conversion.
    if packed {
        cmd.args([
            "-color_range",
            "tv",
            "-colorspace",
            "bt709",
            "-color_primaries",
            "bt709",
            "-color_trc",
            "bt709",
        ]);
    }
    cmd.args(["-i", "pipe:0"]);
    if let Some(path) = audio {
        cmd.arg("-i")
            .arg(path)
            .args(["-map", "0:v:0", "-map", "1:a:0", "-c:a", "aac", "-b:a", "320k"]);
    } else {
        cmd.arg("-an");
    }
    pixel_format(&mut cmd, encoder, packed);
    encode_flags(&mut cmd, encoder, spec.quality);
    cmd.args([
        "-color_range",
        "tv",
        "-colorspace",
        "bt709",
        "-color_primaries",
        "bt709",
        "-color_trc",
        "bt709",
        "-movflags",
        "+faststart",
        "-f",
        "mp4",
    ])
    .arg(out);
    Ok(cmd)
}

/// Shared by Preferences and the export sheet. The adapter used for rendering
/// does not determine which independent media engine FFmpeg can open.
pub const ENCODERS: &[&str] = &[
    "Auto",
    #[cfg(not(target_os = "macos"))]
    "NVIDIA",
    #[cfg(not(target_os = "macos"))]
    "AMD",
    #[cfg(not(target_os = "macos"))]
    "Intel",
    #[cfg(target_os = "linux")]
    "VA-API",
    #[cfg(target_os = "macos")]
    "Apple",
    "CPU",
];

fn device(cmd: &mut Command, encoder: &str) {
    if encoder == "h264_vaapi" {
        // Allow FFmpeg to find the default render node. The exact same
        // device and upload must succeed in the probe before we use it.
        cmd.args(["-init_hw_device", "vaapi=rekala", "-filter_hw_device", "rekala"]);
    }
}

fn pixel_format(cmd: &mut Command, encoder: &str, packed: bool) {
    let filter = match (packed, encoder) {
        (true, "h264_vaapi") => "format=nv12,hwupload",
        (false, "h264_vaapi") => "scale=in_range=pc:out_range=tv:out_color_matrix=bt709,format=nv12,hwupload",
        (true, _) => return,
        (false, _) => "scale=in_range=pc:out_range=tv:out_color_matrix=bt709,format=yuv420p",
    };
    cmd.args(["-vf", filter]);
}

fn encode_flags(cmd: &mut Command, encoder: &str, quality: u8) {
    let q = quality.clamp(12, 34).to_string();
    cmd.args(["-c:v", encoder]);
    match encoder {
        "h264_nvenc" => {
            cmd.args(["-preset", "p5", "-rc", "vbr", "-cq", &q, "-b:v", "0"]);
        }
        "h264_vaapi" => {
            cmd.args(["-rc_mode", "CQP", "-qp", &q]);
        }
        "h264_qsv" => {
            cmd.args(["-global_quality", &q]);
        }
        "h264_amf" => {
            cmd.args(["-quality", "quality", "-rc", "cqp", "-qp_i", &q, "-qp_p", &q]);
        }
        "h264_videotoolbox" => {
            cmd.args(["-b:v", "24M"]);
        }
        _ => {
            cmd.args(["-preset", "fast", "-crf", &q, "-pix_fmt", "yuv420p"]);
        }
    }
}
pub fn choose_encoder(name: &str, size: [u32; 2], code: i32) -> Result<&'static str> {
    probe(name, size, code, || false)
}

fn candidates(name: &str) -> Result<&'static [&'static str]> {
    Ok(match name {
        "NVIDIA" | "h264_nvenc" => &["h264_nvenc"],
        "Intel" | "h264_qsv" => &["h264_qsv"],
        "AMD" | "h264_amf" => &["h264_amf"],
        "VA-API" | "h264_vaapi" => &["h264_vaapi"],
        "Apple" | "h264_videotoolbox" => &["h264_videotoolbox"],
        "CPU" | "libx264" => &["libx264"],
        "Auto" | "" if cfg!(target_os = "macos") => &["h264_videotoolbox", "libx264"],
        "Auto" | "" if cfg!(target_os = "linux") => {
            &["h264_nvenc", "h264_qsv", "h264_amf", "h264_vaapi", "libx264"]
        }
        "Auto" | "" => &["h264_nvenc", "h264_qsv", "h264_amf", "libx264"],
        _ => bail!("Unknown video encoder"),
    })
}

pub(super) fn probe(
    name: &str,
    [w, h]: [u32; 2],
    code: i32,
    cancelled: impl Fn() -> bool,
) -> Result<&'static str> {
    let options = candidates(name)?;
    let fps = Rate::from_code(code)?;
    for &encoder in options {
        let mut cmd = ffmpeg()?;
        device(&mut cmd, encoder);
        cmd.args([
            "-f",
            "lavfi",
            "-i",
            &format!("color=size={w}x{h}:rate={}/{},format=nv12", fps.num, fps.den),
            "-frames:v",
            "2",
        ]);
        pixel_format(&mut cmd, encoder, true);
        encode_flags(&mut cmd, encoder, 20);
        cmd.args(["-f", "null", "-"]);
        let probe = process::capture(&mut cmd, 0, Duration::from_secs(15), || {
            ensure!(!cancelled(), "Cancelled");
            Ok(())
        });
        ensure!(!cancelled(), "Cancelled");
        if probe.is_ok_and(|reply| reply.status.success()) {
            return Ok(encoder);
        }
    }
    bail!("The selected encoder cannot encode this size and frame rate. Select Auto or CPU.")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatic_probes_each_native_choice_before_cpu() -> Result<()> {
        let automatic = candidates("Auto")?;
        ensure!(automatic == candidates("")?);
        ensure!(automatic.last() == Some(&"libx264"));
        ensure!(automatic.len() + 1 == ENCODERS.len());
        for &label in &ENCODERS[1..] {
            let [codec] = candidates(label)? else {
                bail!("Ambiguous encoder {label}")
            };
            ensure!(automatic.contains(codec));
        }
        ensure!(candidates("unknown").is_err());
        Ok(())
    }

    #[test]
    fn vaapi_uploads_nv12_once_and_other_encoders_keep_their_input() -> Result<()> {
        for (name, packed, expected) in [
            ("h264_vaapi", true, "format=nv12,hwupload"),
            (
                "h264_vaapi",
                false,
                "scale=in_range=pc:out_range=tv:out_color_matrix=bt709,format=nv12,hwupload",
            ),
            ("h264_nvenc", true, ""),
            (
                "libx264",
                false,
                "scale=in_range=pc:out_range=tv:out_color_matrix=bt709,format=yuv420p",
            ),
        ] {
            let mut cmd = Command::new("ffmpeg");
            device(&mut cmd, name);
            pixel_format(&mut cmd, name, packed);
            encode_flags(&mut cmd, name, 20);
            let args = cmd.get_args().collect::<Vec<_>>();
            ensure!(args.iter().any(|arg| *arg == "vaapi=rekala") == (name == "h264_vaapi"));
            let filter = args
                .windows(2)
                .find(|a| a[0] == "-vf")
                .and_then(|a| a[1].to_str());
            ensure!(filter.unwrap_or_default() == expected);
        }
        Ok(())
    }
}
