// SPDX-License-Identifier: MPL-2.0
//! Adapters for short editor commands. These receive times in the scene clock
//! unless explicitly marked otherwise in the operation registry.
use super::*;

pub(super) fn preview(e: &mut Editor, args: &Value) -> Result<()> {
    let mode = s(args, "mode");
    ensure!(matches!(mode, "auto" | "live"), "Choose live or auto");
    ensure!(
        e.live || mode != "live",
        "Resume live preview in the editor before requesting live frames"
    );
    if !s(args, "quality").is_empty() {
        e.quality = serde_json::from_value(args["quality"].clone()).context("Unsupported monitor quality")?;
    }
    e.auto_review = mode == "auto";

    Ok(())
}

pub(super) fn puppet(e: &mut Editor, args: &Value, id: &str, t: i32, result: &mut Value) -> Result<()> {
    let action = s(args, "action");
    let coords = arr(args, "points");
    let point = if coords.is_empty() {
        None
    } else {
        ensure!(coords.len() == 2, "Use [u,v]");
        Some([
            coords[0].as_f64().context("Missing u")?,
            coords[1].as_f64().context("Missing v")?,
        ])
    };
    result["pin"] = json!(e.edit("Edit puppet", |p, f, _| {
        let sc = p.source_mut(&f.source)?;
        ensure!(
            (0..sc.ticks).contains(&t),
            "Set the local frame inside the source"
        );
        let row = sc.layer_mut(id)?;
        let pin = row.change_pin(action, s(args, "pin"), s(args, "name"), point, t)?;
        f.select(vec![id.to_owned()]);
        Ok(pin)
    })?);
    result["pins"] = json!(
        e.current()
            .context("Missing pin layer")?
            .pins()
            .iter()
            .map(crate::puppet::Pin::describe)
            .collect::<Vec<_>>()
    );

    Ok(())
}

pub(super) fn range(e: &mut Editor, args: &Value, id: String, t: i32, result: &mut Value) -> Result<()> {
    let action = s(args, "action");
    e.edit("Edit clip", |p, f, _| {
        let first = int(args, "first", t);
        let span = int(args, "duration", 1);
        if action == "split" {
            let new = p.split(&f.source, &[id], t)?;
            result["group"] = json!(new.first());
            result["groups"] = json!(new);
            f.select(new);
        } else {
            use crate::timeline::TimingEdit;
            let edit = match action {
                "move" => {
                    let sc = p.source(&f.source).context("Select a Scene")?;
                    TimingEdit::MoveBy(first.saturating_sub(active_group(sc, &id)?.start))
                }
                "trim" => TimingEdit::Span {
                    start: first,
                    length: span,
                },
                "reset" => TimingEdit::WholeScene,
                _ => bail!("Unknown layer range edit"),
            };
            p.edit_timing(&f.source, &[id], edit)?;
        }
        Ok(())
    })
}
