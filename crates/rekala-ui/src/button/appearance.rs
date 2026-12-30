// SPDX-License-Identifier: MPL-2.0
//! A button has a single purpose. Its state drives both the visual cue and
//! the accessibility information, independently of toolbar density.
use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Purpose {
    Action,
    Status,
    Notification,
    Menu(bool),
    MenuButton(bool),
    Tab(bool),
    Toggle(bool),
    Choice(bool),
}

impl Purpose {
    pub(super) fn semantics(self) -> (egui::Role, Option<bool>) {
        use egui::Role;
        match self {
            Self::Tab(current) => (Role::Tab, Some(current)),
            Self::Choice(current) => (Role::RadioButton, Some(current)),
            Self::Toggle(on) => (Role::Button, Some(on)),
            Self::Menu(_) => (Role::MenuItem, None),
            Self::MenuButton(_) | Self::Action | Self::Status | Self::Notification => (Role::Button, None),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Mark {
    None,
    DisabledChoice,
    Underline,
    Toggle(Color),
    Choice,
    Dot,
}

#[derive(Clone, Copy)]
pub(super) struct Face {
    pub(super) bg: Color,
    pub(super) ink: Color,
    pub(super) mark: Mark,
    pub(super) reverse: bool,
}

impl Face {
    pub(super) fn paint(self, p: &Painter, r: Rect, c: Palette) {
        if !r.is_positive() {
            return;
        }
        match self.mark {
            Mark::Toggle(rim) => {
                p.rect(r, 5, self.bg, Stroke::new(1., rim), StrokeKind::Inside);
            }
            Mark::Choice | Mark::DisabledChoice => {
                p.rect(r, 1, self.bg, Stroke::new(1., c.choice_rim), StrokeKind::Inside);
            }
            Mark::Underline => {
                if self.bg != Color::TRANSPARENT {
                    fill(p, r, self.bg);
                }
                underline(p, r, c.edge);
            }
            _ if self.bg != Color::TRANSPARENT => fill(p, r, self.bg),
            _ => {}
        }
    }
}

impl Button<'_> {
    pub(super) fn face(self, c: Palette, hovered: bool, pressed: bool) -> Face {
        let plain = |bg, ink| Face {
            bg,
            ink,
            mark: Mark::None,
            reverse: false,
        };
        if !self.enabled {
            let mark = match self.purpose {
                Purpose::Toggle(true) => Mark::Toggle(c.weak),
                Purpose::Choice(true) => Mark::DisabledChoice,
                _ => Mark::None,
            };
            let bg = if mark == Mark::None {
                Color::TRANSPARENT
            } else {
                c.control
            };
            return Face {
                mark,
                ..plain(bg, c.weak)
            };
        }
        let flat = if pressed {
            c.control
        } else if hovered {
            c.hover
        } else {
            Color::TRANSPARENT
        };
        let surface = if pressed {
            c.raised
        } else if hovered {
            c.hover
        } else {
            c.control
        };
        match self.purpose {
            Purpose::Tab(current) => Face {
                mark: if current { Mark::Underline } else { Mark::None },
                ..plain(flat, if current { c.teal } else { c.ink })
            },
            Purpose::Menu(open) | Purpose::MenuButton(open) => {
                plain(if open { c.hover } else { flat }, c.ink)
            }
            Purpose::Toggle(true) if self.style == Style::Warning => Face {
                mark: Mark::Toggle(c.amber),
                ..plain(surface, c.amber)
            },
            Purpose::Toggle(true) => Face {
                mark: Mark::Toggle(c.toggle_rim),
                ..plain(
                    if pressed {
                        c.control
                    } else if hovered {
                        c.toggle_hover
                    } else {
                        c.active
                    },
                    c.teal,
                )
            },
            Purpose::Choice(true) => Face {
                mark: Mark::Choice,
                ..plain(
                    if pressed {
                        c.control
                    } else if hovered {
                        c.hover
                    } else {
                        c.choice
                    },
                    c.ink,
                )
            },
            Purpose::Status => plain(surface, c.teal),
            Purpose::Notification => Face {
                mark: Mark::Dot,
                ..plain(surface, c.teal)
            },
            Purpose::Action if self.style == Style::Primary => {
                let bg = if pressed {
                    c.hot
                } else if hovered {
                    c.accent_hover
                } else {
                    c.accent
                };
                Face {
                    reverse: true,
                    ..plain(bg, c.on_accent)
                }
            }
            _ => plain(
                if self.style == Style::Flat { flat } else { surface },
                if self.style == Style::Warning {
                    c.amber
                } else {
                    c.ink
                },
            ),
        }
    }
}
