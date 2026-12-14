use crate::tokens::*;
use iced::{
    Element, Fill, Font, Theme, font,
    widget::{button, checkbox, column, container, progress_bar, row, slider, text, text_input},
};

/// Use native system sans-serif for labels and headings; no remote font dependency.
pub const EMPHASIS: Font = Font {
    weight: font::Weight::Semibold,
    ..Font::DEFAULT
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    Success,
    Danger,
}

impl Variant {
    pub const ALL: [Self; 4] = [Self::Primary, Self::Secondary, Self::Success, Self::Danger];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Primary => "Primary",
            Self::Secondary => "Secondary",
            Self::Success => "Success",
            Self::Danger => "Danger",
        }
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    pub const ALL: [Self; 3] = [Self::Small, Self::Medium, Self::Large];

    pub const fn label(self) -> &'static str {
        match self {
            Self::Small => "Small",
            Self::Medium => "Medium",
            Self::Large => "Large",
        }
    }

    fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Small => (FONT_SM, CONTROL_BUTTON_SM, SPACE_MD),
            Self::Medium => (FONT_MD, CONTROL_BUTTON_MD, SPACE_LG),
            Self::Large => (FONT_LG, CONTROL_BUTTON_LG, SPACE_XL),
        }
    }
}

/// Native Iced styles retain theme-aware text, hover and disabled behavior.
pub fn action_style(theme: &Theme, variant: Variant, status: button::Status) -> button::Style {
    let style_status = if status == button::Status::Pressed {
        button::Status::Hovered
    } else {
        status
    };
    let mut style = match variant {
        Variant::Primary => button::primary(theme, style_status),
        Variant::Secondary => button::secondary(theme, style_status),
        Variant::Success => button::success(theme, style_status),
        Variant::Danger => button::danger(theme, style_status),
    };
    style.border.radius = RADIUS_MD.into();
    if status == button::Status::Pressed {
        style.border.color = style.text_color;
        style.border.width = 2.0;
    }
    style
}

/// No message means disabled. The caller chooses the event and owns its effect.
/// Vertical padding targets at least the tokenized single-line control height,
/// while leaving wrapped labels free to grow.
pub fn action_button<'a, M: Clone + 'a>(
    label: impl Into<String>,
    variant: Variant,
    size: Size,
    on_press: Option<M>,
) -> Element<'a, M> {
    let (font_size, target_height, horizontal) = size.metrics();
    let vertical = ((target_height - font_size) / 2.0).max(SPACE_SM);
    let label: String = label.into();
    button(text(label).size(font_size).font(EMPHASIS))
        .padding([vertical, horizontal])
        .on_press_maybe(on_press)
        .style(move |theme, status| action_style(theme, variant, status))
        .into()
}

/// Preserve the native field's focus/hover behavior with a stronger focus ring.
pub fn field_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let mut style = text_input::default(theme, status);
    style.border.radius = RADIUS_MD.into();
    if matches!(status, text_input::Status::Focused { .. }) {
        style.border.width = 2.0;
        style.border.color = theme.palette().primary;
    }
    style
}

/// A visible label is separate from the placeholder.
pub fn input_field<'a, M: Clone + 'a>(
    label: impl Into<String>,
    placeholder: &str,
    value: &str,
    on_change: impl Fn(String) -> M + 'a,
) -> Element<'a, M> {
    let label: String = label.into();
    column![
        text(label).size(FONT_SM).font(EMPHASIS),
        text_input(placeholder, value)
            .width(Fill)
            .padding(SPACE_MD)
            .size(FONT_MD)
            .on_input(on_change)
            .style(field_style),
    ]
    .spacing(SPACE_SM)
    .width(Fill)
    .into()
}

pub fn check_field<'a, M: Clone + 'a>(
    label: impl Into<String>,
    checked: bool,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Element<'a, M> {
    let label: String = label.into();
    container(
        checkbox(checked)
            .label(label)
            .size(CONTROL_CHECKBOX)
            .text_size(FONT_MD)
            .spacing(SPACE_MD)
            .on_toggle(on_toggle)
            .style(|theme, status| {
                let mut style = checkbox::primary(theme, status);
                style.border.radius = RADIUS_SM.into();
                style
            }),
    )
    .padding([SPACE_SM, SPACE_XS])
    .width(Fill)
    .into()
}

/// Non-finite values are rejected to a safe default; all values are percentages.
pub fn percent(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

fn percentage_heading<'a, M: 'a>(label: String, value: f32) -> Element<'a, M> {
    row![
        text(label).font(EMPHASIS).size(FONT_MD).width(Fill),
        text(format!("{value:.0}%"))
            .size(FONT_SM)
            .font(Font::MONOSPACE),
    ]
    .spacing(SPACE_MD)
    .align_y(iced::alignment::Vertical::Center)
    .into()
}

pub fn range_slider<'a, M: Clone + 'a>(
    label: impl Into<String>,
    value: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M> {
    let value = percent(value);
    column![
        percentage_heading(label.into(), value),
        slider(0.0..=100.0, value, on_change)
            .height(CONTROL_SLIDER)
            .step(1.0_f32)
            .style(|theme, status| {
                let mut style = slider::default(theme, status).with_circular_handle(RADIUS_MD);
                style.rail.width = SPACE_SM;
                style.rail.border.radius = RADIUS_SM.into();
                style
            }),
        row![
            text("0%").size(FONT_SM).width(Fill),
            text("100%").size(FONT_SM)
        ],
    ]
    .spacing(SPACE_XS)
    .width(Fill)
    .into()
}

pub fn progress<'a, M: 'a>(label: impl Into<String>, value: f32) -> Element<'a, M> {
    let value = percent(value);
    column![
        percentage_heading(label.into(), value),
        progress_bar(0.0..=100.0, value)
            .girth(CONTROL_PROGRESS)
            .style(move |theme| {
                let mut style = if value >= 100.0 {
                    progress_bar::success(theme)
                } else {
                    progress_bar::primary(theme)
                };
                style.border.radius = RADIUS_MD.into();
                style
            }),
        text(if value >= 100.0 {
            "Complete"
        } else {
            "In progress"
        })
        .size(FONT_SM),
    ]
    .spacing(SPACE_SM)
    .width(Fill)
    .into()
}

/// A shared panel surface: theme-derived background, text and border, tokenized radius.
pub fn panel_style(theme: &Theme) -> container::Style {
    let mut style = container::bordered_box(theme);
    style.border.radius = RADIUS_LG.into();
    style
}

fn semantic_surface(theme: &Theme, variant: Variant) -> container::Style {
    let palette = theme.extended_palette();
    let (weak, base) = match variant {
        Variant::Primary => (palette.primary.weak, palette.primary.base),
        Variant::Secondary => (palette.secondary.weak, palette.secondary.base),
        Variant::Success => (palette.success.weak, palette.success.base),
        Variant::Danger => (palette.danger.weak, palette.danger.base),
    };
    let mut style = panel_style(theme);
    style.background = Some(weak.color.into());
    style.text_color = Some(weak.text);
    style.border.color = base.color;
    style.border.radius = RADIUS_MD.into();
    style
}

pub fn badge<'a, M: 'a>(label: impl Into<String>, variant: Variant) -> Element<'a, M> {
    let label: String = label.into();
    container(text(label).font(EMPHASIS).size(FONT_SM))
        .padding([SPACE_XS, SPACE_MD])
        .style(move |theme| semantic_surface(theme, variant))
        .into()
}

pub fn card<'a, M: 'a>(
    title: impl Into<String>,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let title: String = title.into();
    let body: Element<'a, M> = body.into();
    container(column![text(title).font(EMPHASIS).size(FONT_LG), body].spacing(SPACE_LG))
        .padding(SPACE_XL)
        .width(Fill)
        .style(panel_style)
        .into()
}

pub fn alert<'a, M: 'a>(
    title: impl Into<String>,
    detail: impl Into<String>,
    variant: Variant,
) -> Element<'a, M> {
    let title: String = title.into();
    let detail: String = detail.into();
    container(
        column![
            text(variant.label()).font(EMPHASIS).size(FONT_SM),
            text(title).font(EMPHASIS).size(FONT_LG),
            text(detail).size(FONT_MD),
        ]
        .spacing(SPACE_SM),
    )
    .padding(SPACE_LG)
    .width(Fill)
    .style(move |theme| semantic_surface(theme, variant))
    .into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Mode, studio_theme};

    #[test]
    fn percent_is_bounded_and_finite() {
        for (input, expected) in [
            (-1.0, 0.0),
            (45.0, 45.0),
            (150.0, 100.0),
            (f32::NAN, 0.0),
            (f32::INFINITY, 0.0),
            (f32::NEG_INFINITY, 0.0),
        ] {
            assert_eq!(percent(input), expected);
        }
    }

    #[test]
    fn size_scale_increases() {
        assert!(Size::Small.metrics().0 < Size::Medium.metrics().0);
        assert!(Size::Medium.metrics().0 < Size::Large.metrics().0);
        assert!(
            Size::ALL
                .windows(2)
                .all(|sizes| sizes[0].metrics().1 < sizes[1].metrics().1)
        );
        for size in Size::ALL {
            assert!(size.metrics().1 >= 44.0);
        }
    }

    #[test]
    fn field_focus_and_button_states_use_shared_style() {
        for mode in [Mode::Light, Mode::Dark] {
            let theme = studio_theme(mode);
            let focused = field_style(&theme, text_input::Status::Focused { is_hovered: false });
            assert_eq!(focused.border.color, theme.palette().primary);
            assert_eq!(focused.border.width, 2.0);
            for variant in Variant::ALL {
                let active = action_style(&theme, variant, button::Status::Active);
                let pressed = action_style(&theme, variant, button::Status::Pressed);
                let disabled = action_style(&theme, variant, button::Status::Disabled);
                assert_ne!(active, pressed);
                assert_ne!(active, disabled);
                assert!(semantic_surface(&theme, variant).text_color.is_some());
            }
        }
    }
}
