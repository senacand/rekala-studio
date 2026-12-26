// SPDX-License-Identifier: MPL-2.0
//! Offline only. Imported material code never bypasses wgpu validation.
use anyhow::{Context, Result};
fn main() -> Result<()> {
    let mut args = std::env::args().skip(1);
    let file = args.next().context("Pass a SPIR-V input")?;
    let out = args.next().context("Pass a WGSL output")?;
    let code = std::fs::read(&file)?;
    let shader = naga::front::spv::parse_u8_slice(
        &code,
        &naga::front::spv::Options {
            adjust_coordinate_space: false,
            ..Default::default()
        },
    )?;
    let mut check = naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    );
    let info = check.validate(&shader)?;
    let wgsl = naga::back::wgsl::write_string(&shader, &info, naga::back::wgsl::WriterFlags::empty())?;
    let validate =
        naga::front::wgsl::parse_str(&wgsl).map_err(|e| anyhow::anyhow!("{}", e.emit_to_string(&wgsl)))?;
    check.validate(&validate)?;
    std::fs::write(out, wgsl)?;
    Ok(())
}
