use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

impl Rgb {
    #[must_use]
    pub const fn new(r: u8, g: u8, b: u8) -> Self {
        Self { r, g, b }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColorFormat {
    Hex,
    Rgb,
    Hsl,
    Hvc,
}

impl ColorFormat {
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Hex => "HEX",
            Self::Rgb => "RGB",
            Self::Hsl => "HSL",
            Self::Hvc => "HVC",
        }
    }

    #[must_use]
    pub fn render(self, color: Rgb) -> String {
        match self {
            Self::Hex => format!("#{:02X}{:02X}{:02X}", color.r, color.g, color.b),
            Self::Rgb => format!("RGB({}, {}, {})", color.r, color.g, color.b),
            Self::Hsl => {
                let hsl = Hsl::from_rgb(color);
                format!(
                    "HSL({}deg, {}%, {}%)",
                    hsl.hue, hsl.saturation, hsl.lightness
                )
            }
            Self::Hvc => {
                let hvc = Hvc::from_rgb(color);
                format!("HVC({}deg, {}%, {}%)", hvc.hue, hvc.value, hvc.chroma)
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hsl {
    pub hue: u16,
    pub saturation: u8,
    pub lightness: u8,
}

impl Hsl {
    #[must_use]
    pub fn from_rgb(color: Rgb) -> Self {
        let components = NormalizedRgb::from(color);
        let hue = hue_degrees(components);
        let lightness = (components.max + components.min) / 2.0;
        let saturation = if components.delta == 0.0 {
            0.0
        } else {
            components.delta / (1.0 - (2.0 * lightness - 1.0).abs())
        };

        Self {
            hue,
            saturation: percent(saturation),
            lightness: percent(lightness),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hvc {
    pub hue: u16,
    pub value: u8,
    pub chroma: u8,
}

impl Hvc {
    #[must_use]
    pub fn from_rgb(color: Rgb) -> Self {
        let components = NormalizedRgb::from(color);

        Self {
            hue: hue_degrees(components),
            value: percent(components.max),
            chroma: percent(components.delta),
        }
    }
}

#[must_use]
pub fn format_color_lines(color: Rgb, formats: &[ColorFormat]) -> String {
    formats
        .iter()
        .map(|format| format.render(color))
        .collect::<Vec<_>>()
        .join("\n")
}

#[derive(Debug, Clone, Copy)]
struct NormalizedRgb {
    r: f32,
    g: f32,
    b: f32,
    max: f32,
    min: f32,
    delta: f32,
}

impl From<Rgb> for NormalizedRgb {
    fn from(color: Rgb) -> Self {
        let r = f32::from(color.r) / 255.0;
        let g = f32::from(color.g) / 255.0;
        let b = f32::from(color.b) / 255.0;
        let max = r.max(g).max(b);
        let min = r.min(g).min(b);

        Self {
            r,
            g,
            b,
            max,
            min,
            delta: max - min,
        }
    }
}

fn hue_degrees(color: NormalizedRgb) -> u16 {
    if color.delta == 0.0 {
        return 0;
    }

    let hue = if color.max == color.r {
        60.0 * (((color.g - color.b) / color.delta).rem_euclid(6.0))
    } else if color.max == color.g {
        60.0 * (((color.b - color.r) / color.delta) + 2.0)
    } else {
        60.0 * (((color.r - color.g) / color.delta) + 4.0)
    };

    hue.round().rem_euclid(360.0) as u16
}

fn percent(value: f32) -> u8 {
    (value * 100.0).round().clamp(0.0, 100.0) as u8
}
