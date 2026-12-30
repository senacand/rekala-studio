// SPDX-License-Identifier: MPL-2.0
//! Keep editor formatting outside the reusable form and picker components.
pub(super) use rekala_ui::{Choice, Form, List};

pub(super) fn ratio([mut w, mut h]: [u32; 2]) -> String {
    let (width, height) = (w, h);
    while h != 0 {
        (w, h) = (h, w % h);
    }
    let divisor = w.max(1);
    format!("{}:{}", width / divisor, height / divisor)
}

/// Keep project, Scene and export presets on the same list. The zero code
/// restores the caller's reference size even when its aspect ratio differs.
pub(super) fn resolutions(
    shape: [u32; 2],
    reference: [u32; 2],
    reference_label: &'static str,
) -> impl Iterator<Item = (u32, [u32; 2], String)> {
    std::iter::once((0, reference, reference_label.to_owned())).chain(
        rekala_studio::export::RESOLUTION_PRESETS
            .into_iter()
            .filter_map(move |code| {
                let [w, h] = rekala_studio::export::dimensions(shape, code).ok()?;
                Some((code, [w, h], format!("{}p", w.min(h))))
            }),
    )
}

pub(super) fn rates(project_rate: Option<i32>) -> impl Iterator<Item = (i32, String, String)> {
    use rekala_studio::animation::{RATES, Rate};
    RATES.into_iter().map(move |code| {
        let detail = if Some(code) == project_rate {
            "Project rate".into()
        } else if let Ok(rate) = Rate::from_code(code)
            && rate.den != 1
        {
            format!("{}/{}", rate.num, rate.den)
        } else {
            String::new()
        };
        (
            code,
            format!("{} fps", super::dialogs::display_rate(code)),
            detail,
        )
    })
}
