//! The user's scrolling-speed choice (issue #6146). The wheel and touchpad themselves are scrolled by the
//! framework's canvas navigation; this module keeps the setting, the document wheel notch, and its multipliers.

/// Screen points one mouse-wheel notch scrolls at 100% zoom: about three lines of body text,
/// like other desktop apps (the framework's default canvas line is 16).
pub const NOTCH_PX: f32 = 56.0;

/// The user's choice for scrolling speed, relative to the platform's normal speed (#6146).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScrollSpeed {
    /// Half the normal scroll speed.
    Slow,
    /// Normal scroll speed for the platform.
    #[default]
    Normal,
    /// Twice the normal scroll speed.
    Fast,
}

impl ScrollSpeed {
    /// All speed choices in presentation order: Slow, Normal, Fast.
    pub const ALL: [Self; 3] = [Self::Slow, Self::Normal, Self::Fast];

    /// The command / JSON code for this speed: `"slow"`, `"normal"`, or `"fast"`.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Slow => "slow",
            Self::Normal => "normal",
            Self::Fast => "fast",
        }
    }

    /// Parses a speed from a string code, case-insensitively.
    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "slow" => Some(Self::Slow),
            "normal" => Some(Self::Normal),
            "fast" => Some(Self::Fast),
            _ => None,
        }
    }

    /// User-facing label: `"Slow"`, `"Normal"`, or `"Fast"`.
    pub const fn label(self) -> &'static str {
        match self {
            Self::Slow => "Slow",
            Self::Normal => "Normal",
            Self::Fast => "Fast",
        }
    }

    /// Speed multiplier relative to normal (1.0).
    pub const fn factor(self) -> f32 {
        match self {
            Self::Slow => 0.5,
            Self::Normal => 1.0,
            Self::Fast => 2.0,
        }
    }

    /// Points the view moves per point of touchpad travel.
    ///
    /// On Wayland (Linux/BSD), touchpads emit point deltas without compositor-side kinetic
    /// scaling or multiplier, which feels 4× slower than under XWayland / X11 (where winit emits
    /// fractional lines, ~1 line per 10 points, multiplied by line speed).
    /// On macOS and web browsers, the host platform already accelerates trackpad deltas and handles
    /// inertia, so Normal speed is 1.0.
    pub fn touchpad_factor(self) -> f32 {
        const NORMAL_TOUCHPAD_FACTOR: f32 = if cfg!(any(target_os = "macos", target_arch = "wasm32")) { 1.0 } else { 4.0 };
        NORMAL_TOUCHPAD_FACTOR * self.factor()
    }

    /// Multiplier for mouse-wheel notch distance.
    pub fn wheel_factor(self) -> f32 {
        self.factor()
    }
}

impl From<String> for ScrollSpeed {
    /// Parses a [`ScrollSpeed`] from a string, falling back to default.
    fn from(s: String) -> Self {
        ScrollSpeed::from_code(&s).unwrap_or_default()
    }
}

impl From<ScrollSpeed> for String {
    /// Converts a [`ScrollSpeed`] to its string representation.
    fn from(s: ScrollSpeed) -> Self {
        s.code().to_string()
    }
}

/// Speeds up a fast wheel spin by how many notches arrive per second. The canvas's eased wheel
/// speeds up only notches that land in separate passes under 0.08 s apart, so on a heavy document
/// (slow passes, several notches in each) or with animations off a free-spinning wheel got no
/// speed-up at all. This one counts notches against the clock instead, and stays at 1 where the
/// canvas's own speed-up works, so the two never stack.
#[derive(Clone, Debug, Default)]
pub struct WheelBoost {
    /// Recent wheel lines (absolute) with the time they arrived.
    recent: std::collections::VecDeque<(f64, f32)>,
    /// The multiplier for the frame being built.
    pub factor: f32,
}

/// Lines in the last [`SPIN_WINDOW`] seconds from which the wheel counts as spinning (10 notches a second).
const SPIN_LINES: f32 = 3.0;
const SPIN_WINDOW: f64 = 0.3;
/// The multiplier one notch of the last second adds, and its cap: the canvas ease's own figures.
const BOOST_STEP: f32 = 0.4;
const BOOST_CAP: f32 = 6.0;
/// Passes longer than this lose the canvas ease's speed-up (its fast-notch gap).
const SLOW_PASS: f32 = 0.08;

impl WheelBoost {
    /// Records `lines` wheel lines seen at `now` and sets [`Self::factor`] for the next frame: above 1
    /// only while the wheel spins fast and the canvas ease cannot speed it up itself (`eased` off,
    /// or passes of `pass_dt` seconds too long for it).
    pub fn update(&mut self, now: f64, lines: f32, pass_dt: f32, eased: bool) {
        if lines > 0.0 && lines.is_finite() {
            self.recent.push_back((now, lines));
        }
        while self.recent.front().is_some_and(|(t, _)| now - t > 1.0 || *t > now) {
            self.recent.pop_front();
        }
        let since = |secs: f64| self.recent.iter().filter(|(t, _)| now - t <= secs).map(|(_, l)| l).sum::<f32>();
        let spinning = since(SPIN_WINDOW) >= SPIN_LINES;
        let canvas_boosts = eased && pass_dt < SLOW_PASS;
        self.factor = if spinning && !canvas_boosts { (1.0 + BOOST_STEP * since(1.0)).min(BOOST_CAP) } else { 1.0 };
    }
}

#[cfg(test)]
mod boost_tests {
    use super::WheelBoost;

    /// A spin of 30 notches a second at 8 frames a second (a heavy document) reaches the full
    /// speed-up; at 60 frames a second with easing the canvas boosts, so this stays 1; slow notches
    /// never boost, and the boost ends once the wheel stops.
    #[test]
    fn fast_spins_on_slow_passes_speed_up_only_where_the_canvas_cannot() {
        let mut b = WheelBoost::default();
        for k in 0..8 {
            b.update(f64::from(k) * 0.125, 3.75, 0.125, true);
        }
        assert_eq!(b.factor, 6.0, "heavy document, fast spin");
        b.update(2.5, 0.0, 0.125, true);
        assert_eq!(b.factor, 1.0, "wheel stopped");

        let mut b = WheelBoost::default();
        for k in 0..60 {
            b.update(f64::from(k) / 60.0, 0.5, 1.0 / 60.0, true);
        }
        assert_eq!(b.factor, 1.0, "the canvas ease boosts at 60 fps");
        b.update(1.0, 0.5, 1.0 / 60.0, false);
        assert!(b.factor > 1.0, "animations off: no canvas boost, so this one");

        let mut b = WheelBoost::default();
        for k in 0..10 {
            b.update(f64::from(k) * 0.5, 1.0, 0.125, true);
        }
        assert_eq!(b.factor, 1.0, "two notches a second is scrolling, not spinning");
    }
}
