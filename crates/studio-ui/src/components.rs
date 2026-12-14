use crate::tokens::*;
use iced::{Element, Fill, Theme, widget::{button, checkbox, column, container, progress_bar, slider, text, text_input}};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Variant {
    #[default]
    Primary,
    Secondary,
    Success,
    Danger,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Size {
    Small,
    #[default]
    Medium,
    Large,
}

impl Size {
    fn metrics(self) -> (f32, f32, f32) {
        match self {
            Self::Small => (FONT_SM, SPACE_SM, SPACE_MD),
            Self::Medium => (FONT_MD, SPACE_MD, SPACE_LG),
            Self::Large => (FONT_LG, SPACE_LG, SPACE_XL),
        }
    }
}

/// No message means disabled. The caller chooses the event and owns its effect.
pub fn action_button<'a, M: Clone + 'a>(
    label: impl Into<String>,
    variant: Variant,
    size: Size,
    on_press: Option<M>,
) -> Element<'a, M> {
    let (font, vertical, horizontal) = size.metrics();
    let label: String = label.into();
    button(text(label).size(font))
        .padding([vertical, horizontal])
        .on_press_maybe(on_press)
        .style(move |theme: &Theme, status| {
            let mut style = match variant {
                Variant::Primary => button::primary(theme, status),
                Variant::Secondary => button::secondary(theme, status),
                Variant::Success => button::success(theme, status),
                Variant::Danger => button::danger(theme, status),
            };
            style.border.radius = RADIUS_MD.into();
            style
        })
        .into()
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
        text(label).size(FONT_MD),
        text_input(placeholder, value)
            .padding(SPACE_MD)
            .size(FONT_MD)
            .on_input(on_change),
    ]
    .spacing(SPACE_SM)
    .into()
}

pub fn check_field<'a, M: Clone + 'a>(
    label: impl Into<String>,
    checked: bool,
    on_toggle: impl Fn(bool) -> M + 'a,
) -> Element<'a, M> {
    let label: String = label.into();
    checkbox(checked).label(label).on_toggle(on_toggle).into()
}

/// Non-finite values are rejected to a safe default; all values are percentages.
pub fn percent(value: f32) -> f32 {
    if value.is_finite() {
        value.clamp(0.0, 100.0)
    } else {
        0.0
    }
}

pub fn range_slider<'a, M: Clone + 'a>(
    label: impl Into<String>,
    value: f32,
    on_change: impl Fn(f32) -> M + 'a,
) -> Element<'a, M> {
    let value = percent(value);
    column![
        text(format!("{}: {:.0}%", label.into(), value)),
        slider(0.0..=100.0, value, on_change),
    ]
    .spacing(SPACE_SM)
    .into()
}

pub fn progress<'a, M: 'a>(label: impl Into<String>, value: f32) -> Element<'a, M> {
    let value = percent(value);
    column![
        text(format!("{}: {:.0}%", label.into(), value)),
        progress_bar(0.0..=100.0, value),
    ]
    .spacing(SPACE_SM)
    .into()
}

fn semantic_surface(theme: &Theme, variant: Variant) -> container::Style {
    let mut style = match variant {
        Variant::Primary => container::primary(theme),
        Variant::Secondary => container::secondary(theme),
        Variant::Success => container::success(theme),
        Variant::Danger => container::danger(theme),
    };
    style.border.radius = RADIUS_SM.into();
    style
}

pub fn badge<'a, M: 'a>(label: impl Into<String>, variant: Variant) -> Element<'a, M> {
    let label: String = label.into();
    container(text(label).size(FONT_SM))
        .padding([SPACE_XS, SPACE_SM])
        .style(move |theme| semantic_surface(theme, variant))
        .into()
}

pub fn card<'a, M: 'a>(
    title: impl Into<String>,
    body: impl Into<Element<'a, M>>,
) -> Element<'a, M> {
    let title: String = title.into();
    let body: Element<'a, M> = body.into();
    container(column![text(title).size(FONT_LG), body].spacing(SPACE_MD))
        .padding(SPACE_XL)
        .width(Fill)
        .style(|theme| {
            let mut style = container::bordered_box(theme);
            style.border.radius = RADIUS_LG.into();
            style
        })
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
        column![text(title).size(FONT_LG), text(detail).size(FONT_MD)]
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

    #[test]
    fn percent_is_bounded_and_finite() {
        for (input, expected) in [(-1.0, 0.0), (45.0, 45.0), (150.0, 100.0), (f32::NAN, 0.0), (f32::INFINITY, 0.0)] {
            assert_eq!(percent(input), expected);
        }
    }

    #[test]
    fn size_scale_increases() {
        assert!(Size::Small.metrics().0 < Size::Medium.metrics().0);
        assert!(Size::Medium.metrics().0 < Size::Large.metrics().0);
    }
}
