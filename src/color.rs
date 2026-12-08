//! sRGB color model with HSL conversion, mixing, and WCAG luminance.
//!
//! All channels are 8-bit sRGB. Mixing happens in linear-light space
//! (sRGB EOTF decoded) so mid-tones behave perceptually correctly;
//! luminance follows the WCAG 2.x relative-luminance formula.

use serde::{Deserialize, Serialize};

/// An sRGB color, channels 0-255.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    /// Alpha 0-255 (255 = opaque).
    #[serde(default = "opaque")]
    pub a: u8,
}

fn opaque() -> u8 {
    255
}

/// HSL color space (h: 0-360, s/l: 0-100).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Hsl {
    pub h: f32,
    pub s: f32,
    pub l: f32,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum ColorError {
    #[error("invalid hex color: {0}")]
    InvalidHex(String),
}

impl Color {
    pub const BLACK: Color = Color {
        r: 0,
        g: 0,
        b: 0,
        a: 255,
    };
    pub const WHITE: Color = Color {
        r: 255,
        g: 255,
        b: 255,
        a: 255,
    };

    pub fn rgb(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b, a: 255 }
    }

    /// Parse `#rgb`, `#rrggbb`, or `#rrggbbaa`.
    pub fn from_hex(s: &str) -> Result<Self, ColorError> {
        let h = s.strip_prefix('#').unwrap_or(s);
        let err = || ColorError::InvalidHex(s.to_string());
        let byte =
            |i: usize| u8::from_str_radix(h.get(i..i + 2).ok_or_else(err)?, 16).map_err(|_| err());
        match h.len() {
            3 => {
                let v =
                    |i: usize| u8::from_str_radix(&h[i..i + 1].repeat(2), 16).map_err(|_| err());
                Ok(Self::rgb(v(0)?, v(1)?, v(2)?))
            }
            6 | 8 => {
                let c = Self {
                    r: byte(0)?,
                    g: byte(2)?,
                    b: byte(4)?,
                    a: if h.len() == 8 { byte(6)? } else { 255 },
                };
                Ok(c)
            }
            _ => Err(err()),
        }
    }

    /// Format as `#rrggbb` (alpha omitted when opaque, else `#rrggbbaa`).
    pub fn to_hex(&self) -> String {
        if self.a == 255 {
            format!("#{:02x}{:02x}{:02x}", self.r, self.g, self.b)
        } else {
            format!("#{:02x}{:02x}{:02x}{:02x}", self.r, self.g, self.b, self.a)
        }
    }

    /// Convert to HSL.
    pub fn to_hsl(&self) -> Hsl {
        let (r, g, b) = (
            self.r as f32 / 255.0,
            self.g as f32 / 255.0,
            self.b as f32 / 255.0,
        );
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;
        if max == min {
            return Hsl {
                h: 0.0,
                s: 0.0,
                l: l * 100.0,
            };
        }
        let d = max - min;
        let s = if l > 0.5 {
            d / (2.0 - max - min)
        } else {
            d / (max + min)
        };
        let h = if max == r {
            60.0 * ((g - b) / d + if g < b { 6.0 } else { 0.0 })
        } else if max == g {
            60.0 * ((b - r) / d + 2.0)
        } else {
            60.0 * ((r - g) / d + 4.0)
        };
        Hsl {
            h,
            s: s * 100.0,
            l: l * 100.0,
        }
    }

    /// Build from HSL (h wraps, s/l clamped 0-100).
    pub fn from_hsl(hsl: Hsl) -> Self {
        let h = hsl.h.rem_euclid(360.0) / 60.0;
        let s = (hsl.s.clamp(0.0, 100.0) / 100.0).min(1.0);
        let l = (hsl.l.clamp(0.0, 100.0) / 100.0).min(1.0);
        let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
        let x = c * (1.0 - ((h % 2.0) - 1.0).abs());
        let m = l - c / 2.0;
        let (r, g, b) = match h as u32 {
            0 => (c, x, 0.0),
            1 => (x, c, 0.0),
            2 => (0.0, c, x),
            3 => (0.0, x, c),
            4 => (x, 0.0, c),
            _ => (c, 0.0, x),
        };
        Self {
            r: ((r + m) * 255.0).round() as u8,
            g: ((g + m) * 255.0).round() as u8,
            b: ((b + m) * 255.0).round() as u8,
            a: 255,
        }
    }

    /// Linear-light mix: `t` in 0.0..=1.0 weights `self` vs `other`.
    /// Alpha is interpolated linearly in gamma space.
    pub fn mix(&self, other: &Color, t: f32) -> Color {
        let t = t.clamp(0.0, 1.0);
        let lin = |c: u8| {
            let v = c as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        let gam = |v: f32| {
            let c = if v <= 0.0031308 {
                v * 12.92
            } else {
                1.055 * v.powf(1.0 / 2.4) - 0.055
            };
            (c * 255.0).round().clamp(0.0, 255.0) as u8
        };
        Color {
            r: gam(lin(self.r) * (1.0 - t) + lin(other.r) * t),
            g: gam(lin(self.g) * (1.0 - t) + lin(other.g) * t),
            b: gam(lin(self.b) * (1.0 - t) + lin(other.b) * t),
            a: (self.a as f32 * (1.0 - t) + other.a as f32 * t).round() as u8,
        }
    }

    /// WCAG 2.x relative luminance (0.0 dark .. 1.0 bright).
    pub fn relative_luminance(&self) -> f32 {
        let lin = |c: u8| {
            let v = c as f32 / 255.0;
            if v <= 0.04045 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(self.r) + 0.7152 * lin(self.g) + 0.0722 * lin(self.b)
    }

    /// WCAG contrast ratio between two colors (1.0 .. 21.0).
    pub fn contrast_ratio(&self, other: &Color) -> f32 {
        let (a, b) = (self.relative_luminance(), other.relative_luminance());
        let (hi, lo) = if a >= b { (a, b) } else { (b, a) };
        (hi + 0.05) / (lo + 0.05)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hex_roundtrip_aaa() {
        // Arrange
        let c = Color::rgb(0x12, 0xAB, 0xEF);
        // Act + Assert
        assert_eq!(Color::from_hex("#12abef").unwrap(), c);
        assert_eq!(Color::from_hex("12ABEF").unwrap().to_hex(), "#12abef");
    }

    #[test]
    fn hex_short_and_alpha_aaa() {
        // Arrange + Act + Assert
        assert_eq!(Color::from_hex("#f00").unwrap(), Color::rgb(255, 0, 0));
        assert_eq!(Color::from_hex("#ff000080").unwrap().a, 0x80);
        assert!(Color::from_hex("#12").is_err());
        assert!(Color::from_hex("#gggggg").is_err());
    }

    #[test]
    fn hsl_roundtrip_aaa() {
        // Arrange
        let c = Color::rgb(200, 60, 60);
        // Act
        let hsl = c.to_hsl();
        let back = Color::from_hsl(hsl);
        // Assert — within 1/255 per channel
        assert!((c.r as i32 - back.r as i32).abs() <= 1);
        assert!((c.g as i32 - back.g as i32).abs() <= 1);
        assert!((c.b as i32 - back.b as i32).abs() <= 1);
    }

    #[test]
    fn grayscale_has_zero_saturation_aaa() {
        // Arrange + Act + Assert
        let hsl = Color::rgb(128, 128, 128).to_hsl();
        assert_eq!(hsl.s, 0.0);
        assert!((hsl.l - 50.196).abs() < 0.01);
    }

    #[test]
    fn mix_endpoints_and_midpoint_aaa() {
        // Arrange
        let black = Color::BLACK;
        let white = Color::WHITE;
        // Act + Assert
        assert_eq!(black.mix(&white, 0.0), black);
        assert_eq!(black.mix(&white, 1.0), white);
        let mid = black.mix(&white, 0.5);
        // linear-light midpoint of black/white is ~188, not 128
        assert!(mid.r > 180 && mid.r < 195);
    }

    #[test]
    fn luminance_and_contrast_aaa() {
        // Arrange
        let black = Color::BLACK;
        let white = Color::WHITE;
        // Act + Assert
        assert!(black.relative_luminance() < 0.001);
        assert!((white.relative_luminance() - 1.0).abs() < 0.001);
        let ratio = black.contrast_ratio(&white);
        assert!((ratio - 21.0).abs() < 0.01);
    }
}
