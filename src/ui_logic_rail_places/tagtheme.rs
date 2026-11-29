//! Fixed tag swatch colours, independent of the active theme and its listing/menu grounds.

// Fixed tag colours in Red, Orange, Yellow, Green, Blue, Purple, Gray order.
pub const CANONICAL: [&str; 7] = [
    "#db2929", "#de882c", "#f4da2f", "#6dca81", "#4f6cbd", "#aa79e2", "#707070",
];
// Two tag inks nearer than this in OKLab read as one colour on a small square.
pub const DISTINCT_OKLAB: f64 = 0.04;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TagTheme {
    // Fixed "#rrggbb" per tag in Red, Orange, Yellow, Green, Blue, Purple, Gray order.
    pub colors: [String; 7],
    pub menu_colors: [String; 7],
    pub fallback: bool,
}

// Sample input: "#c8ccd0" or "ffc8ccd0"; None for anything that is not six or eight hex digits.
pub fn parse(hex: &str) -> Option<[f64; 3]> {
    let s = hex.strip_prefix('#').unwrap_or(hex);
    let s = if s.len() == 8 { &s[2..] } else { s };
    if s.len() != 6 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let channel = |at: usize| {
        u8::from_str_radix(&s[at..at + 2], 16)
            .ok()
            .map(|v| f64::from(v) / 255.0)
    };
    Some([channel(0)?, channel(2)?, channel(4)?])
}

fn linear(c: f64) -> f64 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

pub fn luminance(rgb: [f64; 3]) -> f64 {
    0.2126 * linear(rgb[0]) + 0.7152 * linear(rgb[1]) + 0.0722 * linear(rgb[2])
}

pub fn ratio_of(a: [f64; 3], b: [f64; 3]) -> f64 {
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

fn mix(a: [f64; 3], b: [f64; 3], t: f64) -> [f64; 3] {
    [
        a[0] + (b[0] - a[0]) * t,
        a[1] + (b[1] - a[1]) * t,
        a[2] + (b[2] - a[2]) * t,
    ]
}

// Preserve contrast handling for non-tag palette elements that share this colour utility module.
pub fn ensure_ratio(fg_hex: &str, bg_hex: &str, need: f64) -> String {
    let (Some(fg), Some(bg)) = (parse(fg_hex), parse(bg_hex)) else {
        return fg_hex.to_owned();
    };
    if ratio_of(fg, bg) >= need {
        return fg_hex.to_owned();
    }
    let toward = if luminance(bg) > 0.179 {
        [0.0; 3]
    } else {
        [1.0; 3]
    };
    let (mut lo, mut hi, mut best) = (0.0, 1.0, toward);
    for _ in 0..18 {
        let mid = (lo + hi) / 2.0;
        let candidate = mix(fg, toward, mid);
        if ratio_of(candidate, bg) >= need {
            best = candidate;
            hi = mid;
        } else {
            lo = mid;
        }
    }
    if ratio_of(best, bg) < need {
        best = toward;
    }
    stepped(&hex_of(best), bg, need, toward)
}

fn stepped(hex: &str, bg: [f64; 3], need: f64, toward: [f64; 3]) -> String {
    let mut c = parse(hex).unwrap_or(toward);
    let step = if toward[0] > 0.5 {
        1.0 / 255.0
    } else {
        -1.0 / 255.0
    };
    for _ in 0..255 {
        if ratio_of(c, bg) >= need {
            break;
        }
        let next = c.map(|v| (v + step).clamp(0.0, 1.0));
        if hex_of(next) == hex_of(c) {
            break;
        }
        c = next;
    }
    hex_of(c)
}

pub fn hex_of(rgb: [f64; 3]) -> String {
    let byte = |c: f64| (c.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!(
        "#{:02x}{:02x}{:02x}",
        byte(rgb[0]),
        byte(rgb[1]),
        byte(rgb[2])
    )
}

// Euclidean distance between two "#rrggbb" inks in OKLab; infinite when either is not a colour.
pub fn oklab_distance(a: &str, b: &str) -> f64 {
    let (Some(a), Some(b)) = (parse(a), parse(b)) else {
        return f64::INFINITY;
    };
    let lab = |rgb: [f64; 3]| crate::ui_logic_model_preview::color::oklab(rgb.map(|c| c as f32));
    let (a, b) = (lab(a), lab(b));
    let squared: f32 = (0..3).map(|i| (a[i] - b[i]).powi(2)).sum();
    f64::from(squared.sqrt())
}

// Tags keep exactly these colours in every theme and on every ground.
pub fn tag_theme() -> TagTheme {
    let colors = CANONICAL.map(str::to_owned);
    TagTheme {
        colors: colors.clone(),
        menu_colors: colors,
        fallback: false,
    }
}
