// SPDX-License-Identifier: MPL-2.0
//! Project time is integral and always measured in 1/60 second ticks.
use anyhow::{Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

pub const MAX_TICKS: i32 = 60 * 60 * 60 * 6;
pub const RATES: [i32; 11] = [12, 15, 23976, 24, 25, 29970, 30, 48, 50, 59940, 60];
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rate {
    pub num: i32,
    pub den: i32,
}
impl Rate {
    pub fn from_code(code: i32) -> Result<Self> {
        match code {
            23976 | 29970 | 59940 => Ok(Self {
                num: code / 999 * 1000,
                den: 1001,
            }),
            0 => Ok(Self { num: 60, den: 1 }),
            _ if RATES.contains(&code) => Ok(Self { num: code, den: 1 }),
            _ => bail!("Unsupported frame rate {code}"),
        }
    }
    pub fn code(fps: f64) -> Result<i32> {
        for code in RATES {
            if (Self::from_code(code)?.fps() - fps).abs() < 0.0006 {
                return Ok(code);
            }
        }
        bail!("Unsupported output rate {fps}")
    }
    pub fn fps(self) -> f64 {
        f64::from(self.num) / f64::from(self.den)
    }
    pub fn count(self, ticks: i32) -> i32 {
        let denom = 60 * i64::from(self.den);
        ((i64::from(self.num) * i64::from(ticks.max(0)) + denom - 1) / denom) as i32
    }
    pub fn tick(self, i: i32) -> i32 {
        let n = i64::from(self.num);
        ((i64::from(i) * 60 * i64::from(self.den) + n / 2) / n).clamp(0, i64::from(i32::MAX)) as i32
    }
}
pub fn timecode(t: i32) -> String {
    let f = t.unsigned_abs();
    format!(
        "{}{:02}:{:02}:{:02}",
        if t < 0 { "−" } else { "" },
        f / 3600,
        f / 60 % 60,
        f % 60
    )
}
pub fn parse_duration(v: &str) -> Result<i32> {
    let s = v.trim();
    let t = if let Some(s) = s.strip_suffix('f') {
        s.parse::<i32>()?
    } else if s.contains(':') {
        let mut n = 0i64;
        for part in s.split(':') {
            let val = part.parse::<i32>()?;
            ensure!(val >= 0 && n <= i64::from(MAX_TICKS), "Time out of bounds");
            n = n * 60 + i64::from(val);
        }
        i32::try_from(n)?
    } else {
        (s.trim_end_matches('s').parse::<f64>()? * 60.0).round() as i32
    };
    ensure!(
        (1..=MAX_TICKS).contains(&t),
        "Duration must be between one tick and six hours"
    );
    Ok(t)
}
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "camelCase", default)]
pub struct Key {
    pub frame: i32,
    pub value: f64,
    pub in_slope: f64,
    pub out_slope: f64,
    pub ease: String,
}
impl Key {
    pub fn new(frame: i32, value: f64) -> Self {
        Self {
            frame,
            value,
            ..Default::default()
        }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
#[serde(default)]
pub struct Track {
    pub id: String,
    pub initial: f64,
    pub text: String,
    pub locked: bool,
    pub curve: String,
    pub hold: bool,
    pub keys: Vec<Key>,
    #[serde(flatten)]
    pub extra: serde_json::Map<String, Value>,
}
impl Track {
    pub fn at(&self, f: i32) -> f64 {
        let next = self.keys.partition_point(|k| k.frame <= f);
        let Some(a) = next.checked_sub(1).and_then(|i| self.keys.get(i)) else {
            return self.keys.first().map_or(self.initial, |k| k.value);
        };
        let Some(b) = self.keys.get(next) else {
            return a.value;
        };
        if a.frame == f || self.hold {
            return a.value;
        }
        let span = f64::from(b.frame) - f64::from(a.frame);
        if span <= 0. {
            return a.value;
        }
        let t = (f64::from(f) - f64::from(a.frame)) / span;
        let ease = if a.ease.is_empty() {
            self.curve.as_str()
        } else {
            &a.ease
        };
        let mut v = a.value + (b.value - a.value) * progress(ease, t);
        if ease == "cubic" {
            v += span * t * (1. - t) * ((1. - t) * a.out_slope - t * b.in_slope);
        }
        v
    }
    pub fn key(&self, f: i32) -> bool {
        self.keys.binary_search_by_key(&f, |k| k.frame).is_ok()
    }
    pub fn put(&mut self, k: Key) -> Result<()> {
        ensure!(!self.locked, "{} is locked", self.id);
        ensure!(
            k.frame.unsigned_abs() <= MAX_TICKS as u32
                && k.value.is_finite()
                && k.in_slope.is_finite()
                && k.out_slope.is_finite(),
            "Invalid key"
        );
        ensure!(valid_ease(&k.ease), "Unknown curve {}", k.ease);
        match self.keys.binary_search_by_key(&k.frame, |e| e.frame) {
            Ok(i) => {
                if let Some(e) = self.keys.get_mut(i) {
                    *e = k;
                }
            }
            Err(i) => self.keys.insert(i, k),
        }
        Ok(())
    }
    pub fn set(&mut self, f: i32, v: f64, force_key: bool) -> Result<()> {
        ensure!(!self.locked, "{} is locked", self.id);
        ensure!(v.is_finite(), "Expected a finite value");
        if !force_key && self.keys.is_empty() {
            self.initial = v;
            return Ok(());
        }
        if let Some(k) = self.keys.iter_mut().find(|k| k.frame == f) {
            k.value = v;
            Ok(())
        } else {
            self.put(Key::new(f, v))
        }
    }
    pub fn delete_where(&mut self, f: i32, mut selected: impl FnMut(&Key) -> bool) -> Result<()> {
        ensure!(!self.locked, "{} is locked", self.id);
        let current = self.at(f);
        self.keys.retain(|k| !selected(k));
        if self.keys.is_empty() {
            self.initial = current
        }
        Ok(())
    }
    pub fn toggle(&mut self, f: i32) -> Result<()> {
        if self.key(f) {
            self.delete_where(f, |k| k.frame == f)
        } else {
            self.put(Key::new(f, self.at(f)))
        }
    }
}
pub const CURVES: &[(&str, &str)] = &[
    ("linear", "Linear"),
    ("smooth", "Smooth"),
    ("hold", "Hold"),
    ("easeIn", "Ease in"),
    ("easeOut", "Ease out"),
    ("easeInOut", "Ease in & out"),
    ("glide", "Glide"),
    ("float", "Float"),
    ("rush", "Rush in"),
    ("land", "Soft landing"),
    ("push", "Push through"),
    ("quick", "Quick stop"),
    ("snap", "Snap"),
    ("anticipate", "Anticipation"),
    ("punch", "Punch"),
    ("back", "Overshoot"),
    ("swing", "Swing"),
    ("whip", "Whip"),
    ("bounce", "Bounce"),
    ("bounceIn", "Wind up"),
    ("spring", "Spring"),
    ("elastic", "Elastic"),
    ("steps4", "4 steps"),
    ("steps8", "8 steps"),
];
pub fn curve_category(id: &str) -> &'static str {
    match id {
        "glide" | "float" | "rush" | "land" | "push" | "quick" => "Camera",
        "snap" | "anticipate" | "punch" | "back" | "swing" | "whip" => "Rhythm",
        "bounce" | "bounceIn" | "spring" | "elastic" | "steps4" | "steps8" => "Play",
        _ => "Basics",
    }
}
pub fn curve_list() -> Vec<Value> {
    CURVES
        .iter()
        .map(|(s, n)| {
            let mut item =
                json!({"id":s,"name":n,"label":n,"category":curve_category(s),"handles":handles(s)});
            if let Some(points) = handles(s) {
                item["points"] = json!(points)
            }
            item
        })
        .collect()
}
pub fn valid_ease(id: &str) -> bool {
    matches!(id, "" | "cubic") || CURVES.iter().any(|(k, _)| id == *k) || handles(id).is_some()
}
pub fn handles(id: &str) -> Option<[f64; 4]> {
    Some(match id {
        "linear" => [1. / 3., 1. / 3., 2. / 3., 2. / 3.],
        "smooth" => [1. / 3., 0., 2. / 3., 1.],
        "easeIn" => [0.42, 0., 1., 1.],
        "easeOut" => [0., 0., 0.58, 1.],
        "easeInOut" => [0.42, 0., 0.58, 1.],
        "glide" => [0.18, 0.04, 0.18, 1.],
        "float" => [0.37, 0., 0.63, 1.],
        "rush" => [0.66, 0., 1., 0.49],
        "land" => [0.11, 0.73, 0.19, 1.],
        "push" => [0.25, 0.68, 0.77, 0.31],
        "quick" => [0.05, 0.98, 0.12, 1.],
        "snap" => [0.86, 0., 0.14, 1.],
        "anticipate" => [0.59, -0.48, 0.73, 0.15],
        "punch" => [0.23, 1.48, 0.44, 0.97],
        "back" => [0.34, 1.56, 0.64, 1.],
        "swing" => [0.72, -0.58, 0.25, 1.58],
        "whip" => [0.9, -0.15, 0.1, 1.15],
        _ => {
            if id.len() > 104 {
                return None;
            }
            let mut vals = id
                .strip_prefix("bezier(")?
                .strip_suffix(')')?
                .split(',')
                .map(|s| s.trim().parse::<f64>().ok());
            let c = [vals.next()??, vals.next()??, vals.next()??, vals.next()??];
            if vals.next().is_some()
                || !(0.0..=1.).contains(&c[0])
                || !(0.0..=1.).contains(&c[2])
                || !(-1.0..=2.).contains(&c[1])
                || !(-1.0..=2.).contains(&c[3])
            {
                return None;
            }
            c
        }
    })
}
fn bounce(t: f64) -> f64 {
    let n = 2.75;
    let (u, b) = if t < 1. / n {
        (t, 0.)
    } else if t < 2. / n {
        (t - 1.5 / n, 0.75)
    } else if t < 2.5 / n {
        (t - 2.25 / n, 0.9375)
    } else {
        (t - 2.625 / n, 0.984375)
    };
    7.5625 * u * u + b
}
pub fn progress(name: &str, t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    if t == 0. || t == 1. {
        return t;
    }
    match name {
        "linear" => t,
        "hold" => 0.,
        "bounce" => bounce(t),
        "bounceIn" => 1. - bounce(1. - t),
        "spring" => 1. - (-6.8 * t).exp() * (13. * t).cos(),
        "elastic" => 1. - (-6. * t).exp() * (22. * t).cos(),
        "steps4" => (t * 4.).floor() / 4.,
        "steps8" => (t * 8.).floor() / 8.,
        "smooth" | "" | "cubic" => t * t * (3. - 2. * t),
        _ => {
            let Some([a, b, c, d]) = handles(name) else {
                return t;
            };
            let bez = |u: f64, p: f64, q: f64| u * (3. * (1. - u) * ((1. - u) * p + u * q) + u * u);
            let (mut lo, mut hi) = (0., 1.);
            for _ in 0..30 {
                let mid = (lo + hi) * 0.5;
                if bez(mid, a, c) < t { lo = mid } else { hi = mid }
            }
            bez((lo + hi) * 0.5, b, d)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn clock() -> Result<()> {
        let r = Rate::from_code(29970)?;
        assert_eq!(r.count(60060), 30000);
        assert_eq!(r.tick(30000), 60060);
        assert_eq!(Rate::code(23.976)?, 23976);
        assert!(parse_duration("9:99:99:99:99").is_err());
        Ok(())
    }
    #[test]
    fn tracks() -> Result<()> {
        let mut t = Track::default();
        t.set(0, 2., false)?;
        assert!(t.keys.is_empty());
        t.toggle(0)?;
        t.set(60, 8., false)?;
        assert_eq!(t.at(30), 5.);
        t.delete_where(30, |_| true)?;
        assert_eq!(t.initial, 5.);
        assert!(t.keys.is_empty());
        Ok(())
    }
    #[test]
    fn curves() {
        for (id, _) in CURVES {
            assert_eq!(progress(id, 0.), 0.);
            assert_eq!(progress(id, 1.), 1.);
            assert!(progress(id, 0.5).is_finite());
        }
        assert!(handles("bezier(nan,0,1,1)").is_none());
    }
}
