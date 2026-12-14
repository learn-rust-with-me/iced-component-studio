#![forbid(unsafe_code)]

mod catalog;

use catalog::{Component, filtered};
use iced::{
    Element, Fill, Font, Task, clipboard,
    widget::{button, column, container, radio, responsive, row, scrollable, text, text_input},
};
use studio_ui::{
    EMPHASIS, Mode, Size, Variant, action_button, action_style, alert, badge, card, check_field,
    field_style, input_field, panel_style, progress, range_slider, studio_theme, tokens::*,
};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Pane {
    Catalog,
    #[default]
    Preview,
    Inspector,
}

struct State {
    selected: Component,
    query: String,
    mode: Mode,
    pane: Pane,
    label: String,
    variant: Variant,
    size: Size,
    enabled: bool,
    clicks: u32,
    input: String,
    field_label: String,
    placeholder: String,
    check_label: String,
    checked: bool,
    range_label: String,
    progress_label: String,
    value: f32,
    card_title: String,
    card_body: String,
    alert_detail: String,
    copy_requested: bool,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: Component::Button,
            query: String::new(),
            mode: Mode::Light,
            pane: Pane::Preview,
            label: "Continue".into(),
            variant: Variant::Primary,
            size: Size::Medium,
            enabled: true,
            clicks: 0,
            input: String::new(),
            field_label: "Project name".into(),
            placeholder: "Enter a name".into(),
            check_label: "Enable notifications".into(),
            checked: false,
            range_label: "Volume".into(),
            progress_label: "Download".into(),
            value: 65.0,
            card_title: "Project overview".into(),
            card_body: "Reusable layout with a title and arbitrary child content.".into(),
            alert_detail: "This is an example message. Use a meaningful status title.".into(),
            copy_requested: false,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Query(String),
    Select(Component),
    ToggleTheme,
    ShowPane(Pane),
    Label(String),
    Variant(Variant),
    Size(Size),
    Enabled(bool),
    Clicked,
    Input(String),
    FieldLabel(String),
    Placeholder(String),
    CheckLabel(String),
    Checked(bool),
    RangeLabel(String),
    ProgressLabel(String),
    Value(f32),
    CardTitle(String),
    CardBody(String),
    AlertDetail(String),
    Copy,
    Reset,
}

fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title("Iced Component Studio")
        .theme(|state: &State| studio_theme(state.mode))
        .window(iced::window::Settings {
            size: iced::Size::new(LAYOUT_WINDOW_WIDTH, LAYOUT_WINDOW_HEIGHT),
            min_size: Some(iced::Size::new(LAYOUT_MIN_WIDTH, LAYOUT_MIN_HEIGHT)),
            ..Default::default()
        })
        .centered()
        .run()
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    state.copy_requested = false;
    match message {
        Message::Query(query) => state.query = query,
        Message::Select(selected) => {
            state.selected = selected;
            state.pane = Pane::Preview;
        }
        Message::ShowPane(pane) => state.pane = pane,
        Message::ToggleTheme => {
            state.mode = match state.mode {
                Mode::Light => Mode::Dark,
                Mode::Dark => Mode::Light,
            };
        }
        Message::Label(label) => state.label = label,
        Message::Variant(variant) => state.variant = variant,
        Message::Size(size) => state.size = size,
        Message::Enabled(enabled) => state.enabled = enabled,
        Message::Clicked => {
            if state.enabled {
                state.clicks = state.clicks.saturating_add(1);
            }
        }
        Message::Input(value) => state.input = value,
        Message::FieldLabel(label) => state.field_label = label,
        Message::Placeholder(placeholder) => state.placeholder = placeholder,
        Message::CheckLabel(label) => state.check_label = label,
        Message::Checked(checked) => state.checked = checked,
        Message::RangeLabel(label) => state.range_label = label,
        Message::ProgressLabel(label) => state.progress_label = label,
        Message::Value(value) => state.value = studio_ui::percent(value),
        Message::CardTitle(title) => state.card_title = title,
        Message::CardBody(body) => state.card_body = body,
        Message::AlertDetail(detail) => state.alert_detail = detail,
        Message::Copy => {
            state.copy_requested = true;
            return clipboard::write(snippet(state));
        }
        Message::Reset => {
            *state = State {
                selected: state.selected,
                mode: state.mode,
                query: std::mem::take(&mut state.query),
                pane: state.pane,
                ..State::default()
            };
        }
    }
    Task::none()
}

fn wide_layout(width: f32) -> bool {
    width >= LAYOUT_WIDE_MIN
}

fn nav_button<'a>(
    label: impl Into<String>,
    selected: bool,
    message: Message,
) -> Element<'a, Message> {
    let label: String = label.into();
    let label = if selected {
        format!("Selected: {label}")
    } else {
        label
    };
    button(text(label).size(FONT_SM).font(EMPHASIS))
        .width(Fill)
        .padding([SPACE_MD, SPACE_SM])
        .on_press(message)
        .style(move |theme, status| {
            if selected {
                action_style(theme, Variant::Primary, status)
            } else {
                let mut style = button::subtle(theme, status);
                style.border.radius = RADIUS_MD.into();
                style
            }
        })
        .into()
}

fn section_heading<'a>(label: &'static str) -> Element<'a, Message> {
    text(label).size(FONT_SM).font(EMPHASIS).into()
}

fn view(state: &State) -> Element<'_, Message> {
    let header = row![
        column![
            text("Iced Component Studio").font(EMPHASIS).size(FONT_XL),
            text("COMPONENT LIBRARY / 01").size(FONT_SM),
        ]
        .spacing(SPACE_XS)
        .width(Fill),
        action_button(
            match state.mode {
                Mode::Light => "Switch to dark",
                Mode::Dark => "Switch to light",
            },
            Variant::Secondary,
            Size::Small,
            Some(Message::ToggleTheme),
        ),
    ]
    .spacing(SPACE_MD)
    .align_y(iced::alignment::Vertical::Center);

    let workspace = responsive(move |viewport| {
        if wide_layout(viewport.width) {
            row![
                container(navigation(state))
                    .width(LAYOUT_NAV_WIDTH)
                    .height(Fill),
                container(preview_panel(state)).width(Fill).height(Fill),
                container(inspector(state))
                    .width(LAYOUT_INSPECTOR_WIDTH)
                    .height(Fill),
            ]
            .spacing(SPACE_MD)
            .height(Fill)
            .into()
        } else {
            let tabs = row![
                nav_button(
                    "Catalog",
                    state.pane == Pane::Catalog,
                    Message::ShowPane(Pane::Catalog)
                ),
                nav_button(
                    "Preview",
                    state.pane == Pane::Preview,
                    Message::ShowPane(Pane::Preview)
                ),
                nav_button(
                    "Inspector",
                    state.pane == Pane::Inspector,
                    Message::ShowPane(Pane::Inspector)
                ),
            ]
            .spacing(SPACE_SM);
            let content = match state.pane {
                Pane::Catalog => navigation(state),
                Pane::Preview => preview_panel(state),
                Pane::Inspector => inspector(state),
            };
            column![tabs, content].spacing(SPACE_MD).height(Fill).into()
        }
    });
    let footer = row![
        text(format!(
            "{} / {}",
            state.selected.category(),
            state.selected.name()
        ))
        .size(FONT_SM)
        .width(Fill),
        text("Iced 0.14 · Native widgets").size(FONT_SM),
    ]
    .spacing(SPACE_SM);

    container(column![header, workspace, footer].spacing(SPACE_MD))
        .padding(SPACE_LG)
        .width(Fill)
        .height(Fill)
        .into()
}

fn navigation(state: &State) -> Element<'_, Message> {
    let matches: Vec<_> = filtered(&state.query).collect();
    let mut content = column![
        text("Components").size(FONT_LG).font(EMPHASIS),
        text(format!(
            "{} of {} components",
            matches.len(),
            Component::ALL.len()
        ))
        .size(FONT_SM),
        text("Search catalog").font(EMPHASIS).size(FONT_SM),
        text_input("Name or category", &state.query)
            .on_input(Message::Query)
            .padding(SPACE_SM)
            .size(FONT_SM)
            .style(field_style),
    ]
    .spacing(SPACE_SM);
    if !state.query.is_empty() {
        content = content.push(nav_button(
            "Clear search",
            false,
            Message::Query(String::new()),
        ));
    }
    if matches.is_empty() {
        content = content.push(text("No matches. Try a component name or category.").size(FONT_SM));
    }
    for category in ["Inputs", "Feedback", "Layout"] {
        if matches.iter().any(|item| item.category() == category) {
            content = content.push(section_heading(category));
            for item in matches
                .iter()
                .copied()
                .filter(|item| item.category() == category)
            {
                content = content.push(nav_button(
                    item.name(),
                    item == state.selected,
                    Message::Select(item),
                ));
            }
        }
    }
    container(scrollable(content).height(Fill))
        .padding(SPACE_MD)
        .width(Fill)
        .height(Fill)
        .style(panel_style)
        .into()
}

fn preview_panel(state: &State) -> Element<'_, Message> {
    let theme_label = match state.mode {
        Mode::Light => "Light theme",
        Mode::Dark => "Dark theme",
    };
    let content = column![
        text(state.selected.category()).size(FONT_SM),
        text(state.selected.name()).size(FONT_XL).font(EMPHASIS),
        text(state.selected.description()).size(FONT_MD),
        section_heading("Live preview"),
        container(column![preview(state),].spacing(SPACE_LG))
            .padding(SPACE_XL)
            .width(Fill)
            .style(panel_style),
        row![
            badge(theme_label, Variant::Secondary),
            badge("Interactive", Variant::Primary),
        ]
        .spacing(SPACE_SM),
        text("Edit properties in the inspector. Preview changes are local to this session.")
            .size(FONT_SM),
    ]
    .spacing(SPACE_LG);
    container(scrollable(content).height(Fill))
        .padding(SPACE_MD)
        .width(Fill)
        .height(Fill)
        .into()
}

fn inspector(state: &State) -> Element<'_, Message> {
    let feedback = if state.copy_requested {
        "Copy requested. Paste in your editor to verify the clipboard."
    } else {
        "Copy this expression into a view with the matching State and Message."
    };
    let content = column![
        row![
            text("Properties").size(FONT_LG).font(EMPHASIS).width(Fill),
            action_button(
                "Reset",
                Variant::Secondary,
                Size::Small,
                Some(Message::Reset)
            ),
        ]
        .spacing(SPACE_SM)
        .align_y(iced::alignment::Vertical::Center),
        properties(state),
        section_heading("Rust usage"),
        action_button(
            "Copy Rust usage",
            Variant::Primary,
            Size::Small,
            Some(Message::Copy)
        ),
        text(feedback).size(FONT_SM),
        container(text(snippet(state)).font(Font::MONOSPACE).size(FONT_SM))
            .padding(SPACE_MD)
            .width(Fill)
            .style(panel_style),
    ]
    .spacing(SPACE_MD);
    container(scrollable(content).height(Fill))
        .padding(SPACE_MD)
        .width(Fill)
        .height(Fill)
        .style(panel_style)
        .into()
}

fn preview(state: &State) -> Element<'_, Message> {
    match state.selected {
        Component::Button => column![
            action_button(
                state.label.clone(),
                state.variant,
                state.size,
                state.enabled.then_some(Message::Clicked)
            ),
            text(if state.enabled {
                format!("Pressed {} time(s)", state.clicks)
            } else {
                format!("Disabled · {} press(es)", state.clicks)
            })
            .size(FONT_SM),
        ]
        .spacing(SPACE_MD)
        .into(),
        Component::TextInput => input_field(
            state.field_label.clone(),
            &state.placeholder,
            &state.input,
            Message::Input,
        ),
        Component::Checkbox => {
            check_field(state.check_label.clone(), state.checked, Message::Checked)
        }
        Component::Slider => range_slider(state.range_label.clone(), state.value, Message::Value),
        Component::Progress => progress(state.progress_label.clone(), state.value),
        Component::Badge => badge(state.label.clone(), state.variant),
        Component::Card => card(
            state.card_title.clone(),
            text(state.card_body.clone()).size(FONT_MD),
        ),
        Component::Alert => alert(
            state.label.clone(),
            state.alert_detail.clone(),
            state.variant,
        ),
    }
}

fn properties(state: &State) -> Element<'_, Message> {
    let mut controls = column![].spacing(SPACE_MD);
    if matches!(
        state.selected,
        Component::Button | Component::Badge | Component::Alert
    ) {
        controls = controls.push(input_field(
            "Label",
            "Component label",
            &state.label,
            Message::Label,
        ));
        controls = controls.push(section_heading("Variant"));
        for variant in Variant::ALL {
            controls = controls.push(radio(
                variant.label(),
                variant,
                Some(state.variant),
                Message::Variant,
            ));
        }
    }
    match state.selected {
        Component::Button => {
            controls = controls.push(section_heading("Size"));
            for size in Size::ALL {
                controls =
                    controls.push(radio(size.label(), size, Some(state.size), Message::Size));
            }
            controls = controls.push(check_field("Enabled", state.enabled, Message::Enabled));
        }
        Component::TextInput => {
            controls = controls
                .push(input_field(
                    "Field label",
                    "Visible label",
                    &state.field_label,
                    Message::FieldLabel,
                ))
                .push(input_field(
                    "Placeholder",
                    "Hint text",
                    &state.placeholder,
                    Message::Placeholder,
                ))
                .push(input_field(
                    "Value",
                    "Current value",
                    &state.input,
                    Message::Input,
                ));
        }
        Component::Checkbox => {
            controls = controls
                .push(input_field(
                    "Label",
                    "Checkbox label",
                    &state.check_label,
                    Message::CheckLabel,
                ))
                .push(check_field("Checked", state.checked, Message::Checked));
        }
        Component::Slider => {
            controls = controls
                .push(input_field(
                    "Label",
                    "Slider label",
                    &state.range_label,
                    Message::RangeLabel,
                ))
                .push(range_slider("Value", state.value, Message::Value));
        }
        Component::Progress => {
            controls = controls
                .push(input_field(
                    "Label",
                    "Progress label",
                    &state.progress_label,
                    Message::ProgressLabel,
                ))
                .push(range_slider("Value", state.value, Message::Value));
        }
        Component::Card => {
            controls = controls
                .push(input_field(
                    "Title",
                    "Card heading",
                    &state.card_title,
                    Message::CardTitle,
                ))
                .push(input_field(
                    "Body",
                    "Card content",
                    &state.card_body,
                    Message::CardBody,
                ));
        }
        Component::Alert => {
            controls = controls.push(input_field(
                "Detail",
                "Alert message",
                &state.alert_detail,
                Message::AlertDetail,
            ))
        }
        Component::Badge => {}
    }
    controls.into()
}

fn snippet(state: &State) -> String {
    let label = format!("{:?}", state.label);
    let variant = format!("Variant::{:?}", state.variant);
    match state.selected {
        Component::Button => format!(
            "use studio_ui::{{action_button, Size, Variant}};\n\naction_button(\n    {label},\n    {variant},\n    Size::{:?},\n    {},\n)",
            state.size,
            if state.enabled {
                "Some(Message::Clicked)"
            } else {
                "None"
            }
        ),
        Component::TextInput => format!(
            "use studio_ui::input_field;\n\ninput_field(\n    {:?}, {:?},\n    &state.input, Message::Input,\n)",
            state.field_label, state.placeholder
        ),
        Component::Checkbox => format!(
            "use studio_ui::check_field;\n\ncheck_field(\n    {:?}, state.checked,\n    Message::Checked,\n)",
            state.check_label
        ),
        Component::Slider => format!(
            "use studio_ui::range_slider;\n\nrange_slider(\n    {:?}, state.value, Message::Value,\n)",
            state.range_label
        ),
        Component::Progress => format!(
            "use studio_ui::progress;\n\nprogress({:?}, {:?})",
            state.progress_label, state.value
        ),
        Component::Badge => {
            format!("use studio_ui::{{badge, Variant}};\n\nbadge({label}, {variant})")
        }
        Component::Card => format!(
            "use iced::widget::text;\nuse studio_ui::card;\n\ncard({:?}, text({:?}).size(studio_ui::tokens::FONT_MD))",
            state.card_title, state.card_body
        ),
        Component::Alert => format!(
            "use studio_ui::{{alert, Variant}};\n\nalert(\n    {label},\n    {:?},\n    {variant},\n)",
            state.alert_detail
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn button_state_and_snippet_agree() {
        let mut state = State::default();
        let _ = update(&mut state, Message::Enabled(false));
        let _ = update(&mut state, Message::Clicked);
        let _ = update(&mut state, Message::Variant(Variant::Danger));
        assert_eq!(state.clicks, 0);
        assert!(snippet(&state).contains("Variant::Danger"));
        assert!(snippet(&state).contains("None"));
        let _ = update(&mut state, Message::Enabled(true));
        let _ = update(&mut state, Message::Clicked);
        assert_eq!(state.clicks, 1);
        assert!(snippet(&state).contains("Some(Message::Clicked)"));
    }

    #[test]
    fn all_catalog_items_have_usage() {
        let mut state = State::default();
        for component in Component::ALL {
            let _ = update(&mut state, Message::Select(component));
            assert!(snippet(&state).contains("studio_ui::"));
        }
    }

    #[test]
    fn reset_preserves_selection_theme_and_layout() {
        let mut state = State::default();
        let _ = update(&mut state, Message::Select(Component::Progress));
        let _ = update(&mut state, Message::ToggleTheme);
        let _ = update(&mut state, Message::ShowPane(Pane::Inspector));
        let _ = update(&mut state, Message::Query("Progress".into()));
        let _ = update(&mut state, Message::Value(20.0));
        let _ = update(&mut state, Message::Reset);
        assert_eq!(state.selected, Component::Progress);
        assert_eq!(state.mode, Mode::Dark);
        assert_eq!(state.pane, Pane::Inspector);
        assert_eq!(state.query, "Progress");
        assert_eq!(state.value, 65.0);
    }

    #[test]
    fn editable_card_and_alert_snippets_escape_text() {
        let mut state = State::default();
        let _ = update(&mut state, Message::Select(Component::Card));
        let _ = update(&mut state, Message::CardTitle("My \"card\"".into()));
        let _ = update(&mut state, Message::CardBody("Body".into()));
        assert!(snippet(&state).contains(r#"My \"card\""#));
        assert!(snippet(&state).contains("Body"));
        let _ = update(&mut state, Message::Select(Component::Alert));
        let _ = update(&mut state, Message::AlertDetail("Details".into()));
        assert!(snippet(&state).contains("Details"));
    }

    #[test]
    fn compact_navigation_preserves_state() {
        assert!(!wide_layout(LAYOUT_WIDE_MIN - 1.0));
        assert!(wide_layout(LAYOUT_WIDE_MIN));
        let mut state = State::default();
        let _ = update(&mut state, Message::ShowPane(Pane::Catalog));
        let _ = update(&mut state, Message::Select(Component::Slider));
        assert_eq!(state.pane, Pane::Preview);
        let _ = update(&mut state, Message::Value(160.0));
        assert_eq!(state.value, 100.0);
        let _ = update(&mut state, Message::ShowPane(Pane::Inspector));
        assert_eq!(state.selected, Component::Slider);
    }
}
