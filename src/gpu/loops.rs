// SPDX-License-Identifier: MPL-2.0
//! Preserve values captured in the body of loops translated from SPIR-V.
//!
//! Naga 30 emits an HLSL "continuing" block at the *start* of the next
//! iteration. An expression captured by a WGSL let in the loop body may
//! then be reloaded after an earlier store in that block. For example,
//! Smoke's density used the next octave's (halved) weight. Keep the
//! statements in their original scope when there is a single back edge.
use wgpu::naga::{
    self, Block, Statement,
    valid::{Capabilities, ValidationFlags, Validator},
};

/// Only translate well-formed, validated WGSL. Any other source takes the
/// usual wgpu path, including its source diagnostics. Device validation
/// still runs on the resulting module.
pub(super) fn prepare(code: &str) -> Option<naga::Module> {
    let mut module = naga::front::wgsl::parse_str(code).ok()?;
    Validator::new(ValidationFlags::all(), Capabilities::default())
        .validate(&module)
        .ok()?;
    let mut changed = false;
    for (_, function) in module.functions.iter_mut() {
        visit(&mut function.body, &mut changed);
    }
    for entry in &mut module.entry_points {
        visit(&mut entry.function.body, &mut changed);
    }
    changed.then_some(module)
}

fn visit(block: &mut Block, changed: &mut bool) {
    for statement in block.iter_mut() {
        match statement {
            Statement::Block(inner) => visit(inner, changed),
            Statement::If { accept, reject, .. } => {
                visit(accept, changed);
                visit(reject, changed);
            }
            Statement::Switch { cases, .. } => {
                for case in cases {
                    visit(&mut case.body, changed);
                }
            }
            Statement::Loop {
                body,
                continuing,
                break_if,
            } => {
                visit(body, changed);
                visit(continuing, changed);
                if break_if.is_none() && !continuing.is_empty() {
                    *changed |= inline_tail(body, continuing);
                }
            }
            _ => {}
        }
    }
}

/// For `if (active) { ... continue; } else { break; }` at the very end
/// of a loop, execute the increment directly in the successful branch.
/// An earlier continue, even in a switch, would skip the increment.
fn inline_tail(body: &mut Block, continuing: &mut Block) -> bool {
    let Some((Statement::If { accept, reject, .. }, prefix)) = body.split_last_mut() else {
        return false;
    };
    let Some((Statement::Continue, before)) = accept.split_last() else {
        return false;
    };
    if !matches!(&reject[..], [Statement::Break]) || has_continue(prefix) || has_continue(before) {
        return false;
    }
    let index = before.len();
    accept.splice(index.., std::mem::take(continuing));
    true
}

fn has_continue(block: &[Statement]) -> bool {
    block.iter().any(|s| match s {
        Statement::Continue => true,
        Statement::Block(inner) => has_continue(inner),
        Statement::If { accept, reject, .. } => has_continue(accept) || has_continue(reject),
        Statement::Switch { cases, .. } => cases.iter().any(|case| has_continue(&case.body)),
        // A continue inside a nested loop targets that loop.
        _ => false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::{Context, Result, ensure};

    fn validate(code: &str) -> Result<()> {
        let module = naga::front::wgsl::parse_str(code)?;
        Validator::new(ValidationFlags::all(), Capabilities::default()).validate(&module)?;
        Ok(())
    }

    #[test]
    fn generated_noise_loops_stay_valid_after_translation() -> Result<()> {
        for shader in [
            include_str!("../../shaders/generated/Smoke.wgsl"),
            include_str!("../../shaders/generated/Atmosphere.wgsl"),
            include_str!("../../shaders/generated/Lighting.wgsl"),
        ] {
            let module = prepare(shader).context("Missing noise loop translation")?;
            Validator::new(ValidationFlags::all(), Capabilities::default()).validate(&module)?;
        }
        Ok(())
    }

    #[test]
    fn skip_early_continues_and_break_if() -> Result<()> {
        for code in [
            "fn f() { var i=0; loop {
                switch i { case 1: { continue; } default: {} }
                if i<4 { continue; } else { break; }
                continuing { i+=1; }
            }}",
            "fn f() { var i=0; loop {
                if i<4 { continue; } else { break; }
                continuing { i+=1; break if i==2; }
            }}",
        ] {
            validate(code)?;
            ensure!(prepare(code).is_none());
        }
        ensure!(prepare("fn invalid() { continuing }").is_none());
        Ok(())
    }
}
