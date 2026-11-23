use num_rational::Ratio;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};
use std::{
    fmt,
    ops::{Add, Div, Mul, Neg, Sub},
    str::FromStr,
};

/// Exact rational inches. Conversion to f64 is only for drawing, estimates and UI snapping.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Length(pub Ratio<i128>);

impl Length {
    pub const ZERO: Self = Self(Ratio::new_raw(0, 1));
    pub fn inch(n: i64, d: i64) -> Self {
        Self(Ratio::new(n as i128, d as i128))
    }
    pub fn whole(n: i64) -> Self {
        Self::inch(n, 1)
    }
    pub fn mm(n: i64, d: i64) -> Self {
        Self::inch(n * 5, d * 127)
    }
    pub fn from_inches(value: f64) -> Self {
        if !value.is_finite() {
            return Self::ZERO;
        }
        format!("{:.6}", value.clamp(-100000., 100000.))
            .parse()
            .unwrap_or(Self::ZERO)
    }
    pub fn inches(self) -> f64 {
        *self.0.numer() as f64 / *self.0.denom() as f64
    }
    pub fn millimeters(self) -> f64 {
        self.inches() * 25.4
    }
    pub fn abs(self) -> Self {
        if self < Self::ZERO { -self } else { self }
    }
    pub fn min(self, other: Self) -> Self {
        std::cmp::min(self, other)
    }
    pub fn max(self, other: Self) -> Self {
        std::cmp::max(self, other)
    }
    pub fn snap(self, step: Self) -> Self {
        if step <= Self::ZERO {
            return self;
        }
        step * (self.inches() / step.inches()).round() as i64
    }
    pub fn display(self) -> String {
        DisplayUnits::Inches.format(self)
    }
}
/// Presentation only. Exact Display/serde and arithmetic remain unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum DisplayUnits {
    #[default]
    Inches,
    Millimeters,
}
impl DisplayUnits {
    pub fn input(self, value: Length) -> String {
        match self {
            Self::Inches if *value.0.denom() <= 64 && 64 % *value.0.denom() == 0 => {
                value.to_string()
            }
            Self::Inches => format!("{:.3} in", value.inches()),
            Self::Millimeters => format!("{:.2} mm", value.millimeters()),
        }
    }
    pub fn format(self, value: Length) -> String {
        let text = self.input(value);
        if text.parse::<Length>().ok() == Some(value) {
            text
        } else {
            format!("≈{text}")
        }
    }
}

impl FromStr for Length {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, String> {
        let s = s.trim().replace('″', "\"").replace('−', "-");
        let (raw, unit) = if let Some(v) = s.strip_suffix("mm") {
            (v.trim(), "mm")
        } else if let Some(v) = s.strip_suffix("in") {
            (v.trim(), "in")
        } else if let Some(v) = s.strip_suffix("ft") {
            (v.trim(), "ft")
        } else if let Some(v) = s.strip_suffix('"') {
            (v.trim(), "in")
        } else if let Some(v) = s.strip_suffix('\'') {
            (v.trim(), "ft")
        } else {
            (s.as_str(), "in")
        };
        if raw.is_empty() || raw.len() > 48 {
            return Err("Enter a measurement such as 24, 24 1/2 in, or 533 mm".into());
        }
        let negative = raw.starts_with('-');
        let raw = raw.strip_prefix('-').unwrap_or(raw);
        let parse_piece = |v: &str| -> Result<Ratio<i128>, String> {
            if let Some((n, d)) = v.split_once('/') {
                let n: i128 = n.parse::<u64>().map_err(|_| "Invalid numerator")? as i128;
                let d: i128 = d.parse::<u64>().map_err(|_| "Invalid denominator")? as i128;
                if !(1..=1_000_000_000_000).contains(&d) || n > 100_000_000_000_000_000 {
                    return Err("Fraction is out of range".into());
                }
                Ok(Ratio::new(n, d))
            } else if let Some((w, f)) = v.split_once('.') {
                if f.len() > 6 || f.is_empty() || !f.bytes().all(|x| x.is_ascii_digit()) {
                    return Err("Use at most six decimal places".into());
                }
                let w: i64 = if w.is_empty() {
                    0
                } else {
                    w.parse().map_err(|_| "Invalid whole number")?
                };
                let n: i64 = f.parse().map_err(|_| "Invalid decimal")?;
                if !(0..=100000).contains(&w) {
                    return Err("Measurement is out of range".into());
                }
                let d = 10_i64.pow(f.len() as u32);
                Ok(Ratio::new((w * d + n) as i128, d as i128))
            } else {
                let n: i64 = v.parse().map_err(|_| "Invalid measurement")?;
                if !(0..=100000).contains(&n) {
                    return Err("Measurement is out of range".into());
                }
                Ok(Ratio::from_integer(n as i128))
            }
        };
        let words: Vec<_> = raw.split_whitespace().collect();
        if words.is_empty() || words.len() > 2 {
            return Err("Use a whole number, fraction, or mixed fraction".into());
        }
        let mut value = parse_piece(words[0])?;
        if words.len() == 2 {
            value += parse_piece(words[1])?;
        }
        if negative {
            value = -value;
        }
        value *= match unit {
            "mm" => Ratio::new(5, 127),
            "ft" => Ratio::from_integer(12),
            _ => Ratio::from_integer(1),
        };
        if value < Ratio::from_integer(-100000) || value > Ratio::from_integer(100000) {
            return Err("Measurement exceeds supported range".into());
        }
        Ok(Self(value))
    }
}
impl fmt::Display for Length {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let n = *self.0.numer();
        let d = *self.0.denom();
        let sign = if n < 0 { "-" } else { "" };
        let n = n.abs();
        let whole = n / d;
        let rest = n % d;
        if rest == 0 {
            write!(f, "{sign}{whole} in")
        } else if whole == 0 {
            write!(f, "{sign}{rest}/{d} in")
        } else {
            write!(f, "{sign}{whole} {rest}/{d} in")
        }
    }
}
impl Serialize for Length {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}
impl<'de> Deserialize<'de> for Length {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        String::deserialize(d)?.parse().map_err(D::Error::custom)
    }
}
impl Add for Length {
    type Output = Self;
    fn add(self, rhs: Self) -> Self {
        Self(self.0 + rhs.0)
    }
}
impl Sub for Length {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self {
        Self(self.0 - rhs.0)
    }
}
impl Neg for Length {
    type Output = Self;
    fn neg(self) -> Self {
        Self(-self.0)
    }
}
impl Mul<i64> for Length {
    type Output = Self;
    fn mul(self, rhs: i64) -> Self {
        Self(self.0 * (rhs as i128))
    }
}
impl Div<i64> for Length {
    type Output = Self;
    fn div(self, rhs: i64) -> Self {
        Self(self.0 / (rhs as i128))
    }
}
impl From<i64> for Length {
    fn from(v: i64) -> Self {
        Self::whole(v)
    }
}
