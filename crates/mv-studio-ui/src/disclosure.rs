// SPDX-License-Identifier: MPL-2.0
//! Disclosure rows share one interaction pattern. The panel owns its open
//! state, including any defaults that depend on the selected object.
use super::*;
use std::hash::Hash;

/// The scope is a layer ID or layer kind. The key is an enum owned by the
/// screen. A read does not allocate, even for a long list of closed groups.
pub struct DisclosureState<K>(HashMap<String, HashMap<K, bool>>);

impl<K> Default for DisclosureState<K> {
    fn default() -> Self {
        Self(HashMap::new())
    }
}
impl<K: Hash + Eq> DisclosureState<K> {
    pub fn open(&self, scope: &str, key: K, initial: bool) -> bool {
        self.0
            .get(scope)
            .and_then(|rows| rows.get(&key))
            .copied()
            .unwrap_or(initial)
    }
    pub fn set(&mut self, scope: &str, key: K, open: bool) {
        self.0.entry(scope.to_owned()).or_default().insert(key, open);
    }
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

impl Kit {
    /// Pass only the expandable portion of the header. Trailing buttons
    /// keep their own hit targets, focus rings and keyboard shortcuts.
    pub fn disclosure(
        &self,
        ui: &Ui,
        r: Rect,
        key: impl egui::AsIdSalt,
        title: &str,
        open: bool,
    ) -> Response {
        let hit = control(ui, r, ("disclosure", key), true);
        describe(&hit, egui::Role::DisclosureTriangle, title, true, Some(open));
        let c = self.colors;
        let p = &ui.painter().with_clip_rect(r);
        self.icon(
            p,
            r.left_center() + vec2(7., 0.),
            if open { Icon::Down } else { Icon::Right },
            14.,
            c.secondary,
        );
        let text = area(r, 20., 0., r.width() - 22., r.height());
        let visible = ellipsis(p, title, metrics::BODY, text.width());
        label(
            p,
            text,
            &visible,
            metrics::BODY,
            if hit.hovered() { c.teal } else { c.ink },
        );
        focus_control(&hit, p, c);
        if visible != title {
            hit.on_hover_text(title)
        } else {
            hit
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn scoped_defaults_and_clear() {
        #[derive(Hash, PartialEq, Eq)]
        enum Row {
            Appearance,
            Motion,
        }
        let mut state = DisclosureState::default();
        assert!(state.open("Title", Row::Appearance, true));
        state.set("Title", Row::Appearance, false);
        assert!(!state.open("Title", Row::Appearance, true));
        assert!(state.open("Other", Row::Appearance, true));
        assert!(state.open("Title", Row::Motion, true));
        state.clear();
        assert!(state.open("Title", Row::Appearance, true));
    }
}
