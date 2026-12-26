// SPDX-License-Identifier: MPL-2.0
//! Keep editor formatting outside the reusable form and picker components.
pub(super) use mv_studio_ui::{Choice, Form, List};

pub(super) fn ratio([mut w, mut h]: [u32; 2]) -> String {
    let (width, height) = (w, h);
    while h != 0 {
        (w, h) = (h, w % h);
    }
    let divisor = w.max(1);
    format!("{}:{}", width / divisor, height / divisor)
}
