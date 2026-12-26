// SPDX-License-Identifier: MPL-2.0
//! Translate commands addressing a placement into the source clock.
use super::{operations::Clock, *};
pub use crate::scope::Scope;
use std::borrow::Cow;
impl Scope {
    /// Only placement-specific coordinates need a private copy. This matters for
    /// large declarative documents sent while editing a nested shot.
    pub(super) fn localize<'a>(&self, clock: Clock, a: &'a Value) -> Result<Cow<'a, Value>> {
        if self.layers.is_empty() || clock == Clock::Handler {
            return Ok(Cow::Borrowed(a));
        }
        let fields: &[&str] = match clock {
            Clock::Range => &["frame", "first", "last"],
            _ => &["frame"],
        };
        if !fields.iter().any(|field| a.get(*field).is_some()) && arr(a, "keys").is_empty() {
            return Ok(Cow::Borrowed(a));
        }
        let adjust = |v: &mut Value| -> Result<()> {
            let frame = v
                .as_i64()
                .and_then(|x| i32::try_from(x).ok())
                .context("Invalid frame")?;
            ensure!(
                (self.first..=self.last).contains(&frame),
                "Keep the range inside this placement or open the full source."
            );
            *v = json!(self.local(frame));
            Ok(())
        };
        let mut out = a.clone();
        for field in fields {
            if let Some(frame) = out.get_mut(*field) {
                adjust(frame)?;
            }
        }
        if let Some(keys) = out.get_mut("keys").and_then(Value::as_array_mut) {
            for row in keys {
                adjust(row.get_mut("frame").context("Each key needs a frame")?)?;
            }
        }
        Ok(Cow::Owned(out))
    }
    pub fn open(e: &mut Editor, id: &str) -> Result<()> {
        if id == "parent" {
            return e.back();
        }
        if let Some(layer) = e
            .scene()?
            .layer(id)
            .filter(|l| matches!(l.kind.as_str(), "scene" | "set") || b(&l.meta, "sceneTexture"))
        {
            return e.open_source(&layer.source.clone(), Some(id));
        }
        Self::resolve(&e.project, id)?.enter(e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mcp::operations::Operation;

    fn placement() -> Scope {
        Scope {
            source: "close".into(),
            clock: "main".into(),
            path: "main/clip".into(),
            first: 78,
            last: 145,
            origin: 70,
            layers: vec!["clip".into()],
        }
    }

    #[test]
    fn only_placement_times_are_localized() -> Result<()> {
        let scope = placement();
        let input = json!({"frame":92,"first":78,"last":145,"keys":[{"frame":80}]});
        for op in [Operation::EditTrack, Operation::NavigateTimeline] {
            let output = scope.localize(op.clock(), &input)?;
            assert_eq!(
                *output,
                json!({"frame":22,"first":8,"last":75,"keys":[{"frame":10}]})
            );
        }
        for op in [Operation::EditLayerRange, Operation::EditVideo] {
            let output = scope.localize(op.clock(), &input)?;
            assert_eq!(output["first"], 78);
            assert_eq!(output["frame"], 22);
        }
        assert!(matches!(
            scope.localize(Operation::EditPuppet.clock(), &input)?,
            Cow::Borrowed(_)
        ));
        assert!(matches!(
            scope.localize(Operation::ComposeProject.clock(), &json!({"document":{}}))?,
            Cow::Borrowed(_)
        ));
        assert_eq!(input["keys"][0]["frame"], 80);
        Ok(())
    }

    #[test]
    fn invalid_or_out_of_bounds_key_is_rejected() {
        let scope = placement();
        for key in [json!(true), json!({}), json!({"frame":146}), json!({"frame":77})] {
            assert!(scope.localize(Clock::Frame, &json!({"keys":[key]})).is_err());
        }
    }
}
