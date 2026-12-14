use crate::tokens::*;
use iced::{Color, Theme, theme::Palette};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Light,
    Dark,
}

fn rgb(value: [u8; 3]) -> Color {
    Color::from_rgb8(value[0], value[1], value[2])
}

pub fn studio_theme(mode: Mode) -> Theme {
    let (name, colors) = match mode {
        Mode::Light => (
            "Studio Light",
            [
                LIGHT_BACKGROUND,
                LIGHT_TEXT,
                LIGHT_PRIMARY,
                LIGHT_SUCCESS,
                LIGHT_DANGER,
                LIGHT_WARNING,
            ],
        ),
        Mode::Dark => (
            "Studio Dark",
            [
                DARK_BACKGROUND,
                DARK_TEXT,
                DARK_PRIMARY,
                DARK_SUCCESS,
                DARK_DANGER,
                DARK_WARNING,
            ],
        ),
    };
    Theme::custom(
        name,
        Palette {
            background: rgb(colors[0]),
            text: rgb(colors[1]),
            primary: rgb(colors[2]),
            success: rgb(colors[3]),
            danger: rgb(colors[4]),
            warning: rgb(colors[5]),
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn luminance(color: [u8; 3]) -> f64 {
        let linear = color.map(|value| {
            let c = f64::from(value) / 255.0;
            if c <= 0.04045 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        });
        0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
    }

    #[test]
    fn base_text_contrast_meets_aa_target() {
        for (fg, bg) in [(LIGHT_TEXT, LIGHT_BACKGROUND), (DARK_TEXT, DARK_BACKGROUND)] {
            let (a, b) = (luminance(fg), luminance(bg));
            assert!((a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5);
        }
    }

    #[test]
    fn themes_use_distinct_palettes() {
        let light = studio_theme(Mode::Light).palette();
        let dark = studio_theme(Mode::Dark).palette();
        assert_ne!(light.background, dark.background);
        assert_eq!(light.primary, rgb(LIGHT_PRIMARY));
        assert_eq!(dark.primary, rgb(DARK_PRIMARY));
    }
}
