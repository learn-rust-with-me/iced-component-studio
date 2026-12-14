#![forbid(unsafe_code)]

mod catalog;

use catalog::{Component, filtered};
use iced::{Element, Fill, Font, Task, Theme, clipboard, widget::{button, checkbox, column, container, row, scrollable, slider, text, text_input}};
use studio_ui::{Mode, Size, Variant, action_button, alert, badge, card, check_field, input_field, progress, range_slider, studio_theme, tokens::*};

struct State {
    selected: Component,
    query: String,
    mode: Mode,
    label: String,
    variant: Variant,
    size: Size,
    enabled: bool,
    clicks: u32,
    input: String,
    checked: bool,
    value: f32,
}

impl Default for State {
    fn default() -> Self {
        Self {
            selected: Component::Button,
            query: String::new(),
            mode: Mode::Light,
            label: "Continue".into(),
            variant: Variant::Primary,
            size: Size::Medium,
            enabled: true,
            clicks: 0,
            input: String::new(),
            checked: false,
            value: 65.0,
        }
    }
}

#[derive(Debug, Clone)]
enum Message {
    Query(String),
    Select(Component),
    ToggleTheme,
    Label(String),
    Variant(Variant),
    Size(Size),
    Enabled(bool),
    Clicked,
    Input(String),
    Checked(bool),
    Value(f32),
    Copy,
    Reset,
}

fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title("Iced Component Studio")
        .theme(|state: &State| studio_theme(state.mode))
        .window_size((1180.0, 760.0))
        .centered()
        .run()
}

fn update(state: &mut State, message: Message) -> Task<Message> {
    match message {
        Message::Query(query) => state.query = query,
        Message::Select(selected) => state.selected = selected,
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
        Message::Checked(checked) => state.checked = checked,
        Message::Value(value) => state.value = studio_ui::percent(value),
        Message::Copy => return clipboard::write(snippet(state)),
        Message::Reset => {
            let defaults = State::default();
            state.label = defaults.label;
            state.variant = defaults.variant;
            state.size = defaults.size;
            state.enabled = defaults.enabled;
            state.clicks = defaults.clicks;
            state.input = defaults.input;
            state.checked = defaults.checked;
            state.value = defaults.value;
        }
    }
    Task::none()
}

fn view(state: &State) -> Element<'_, Message> {
    let header = row![
        column![text("Iced Component Studio").size(FONT_XL), text("Reusable desktop UI / v0.1.0").size(FONT_SM)].width(Fill),
        button(match state.mode { Mode::Light => "Dark mode", Mode::Dark => "Light mode" }).on_press(Message::ToggleTheme).padding(SPACE_MD),
    ].spacing(SPACE_LG);

    let mut navigation = column![
        text("COMPONENTS").size(FONT_SM),
        text_input("Search name or category", &state.query).on_input(Message::Query).padding(SPACE_SM),
    ].spacing(SPACE_SM);
    let matches: Vec<_> = filtered(&state.query).collect();
    if matches.is_empty() {
        navigation = navigation.push(text("No matching components"));
    }
    for category in ["Inputs", "Feedback", "Layout"] {
        if matches.iter().any(|item| item.category() == category) {
            navigation = navigation.push(text(category).size(FONT_SM));
            for item in matches.iter().copied().filter(|item| item.category() == category) {
                let variant = if item == state.selected { Variant::Primary } else { Variant::Secondary };
                navigation = navigation.push(action_button(item.name(), variant, Size::Small, Some(Message::Select(item))));
            }
        }
    }
    let nav = container(scrollable(navigation).height(Fill)).padding(SPACE_MD).width(220).height(Fill).style(container::bordered_box);

    let preview_panel = column![
        text(state.selected.name()).size(FONT_XL),
        text(state.selected.description()).size(FONT_MD),
        text("LIVE PREVIEW").size(FONT_SM),
        card("Interactive example", preview(state)),
        text("Interact with the preview. Changes stay in this session.").size(FONT_SM),
    ].spacing(SPACE_LG);
    let center = container(scrollable(preview_panel).height(Fill)).padding(SPACE_LG).width(Fill).height(Fill);

    let inspector = column![
        row![text("PROPERTIES").size(FONT_SM).width(Fill), button("Reset").on_press(Message::Reset)],
        properties(state),
        text("RUST USAGE").size(FONT_SM),
        button("Copy Rust usage").on_press(Message::Copy).padding(SPACE_MD),
        text("Use inside your view; define the matching State and Message in the consumer.").size(FONT_SM),
        container(text(snippet(state)).font(Font::MONOSPACE).size(FONT_SM)).padding(SPACE_MD).width(Fill).style(container::bordered_box),
    ].spacing(SPACE_MD);
    let right = container(scrollable(inspector).height(Fill)).padding(SPACE_MD).width(350).height(Fill).style(container::bordered_box);

    container(column![header, row![nav, center, right].spacing(SPACE_MD).height(Fill)].spacing(SPACE_LG))
        .padding(SPACE_LG)
        .width(Fill)
        .height(Fill)
        .into()
}

fn preview(state: &State) -> Element<'_, Message> {
    match state.selected {
        Component::Button => column![
            action_button(state.label.clone(), state.variant, state.size, state.enabled.then_some(Message::Clicked)),
            text(format!("Pressed {} time(s)", state.clicks)),
        ].spacing(SPACE_MD).into(),
        Component::TextInput => input_field("Project name", "Enter a name", &state.input, Message::Input),
        Component::Checkbox => check_field("Enable notifications", state.checked, Message::Checked),
        Component::Slider => range_slider("Volume", state.value, Message::Value),
        Component::Progress => progress("Download", state.value),
        Component::Badge => badge(state.label.clone(), state.variant),
        Component::Card => card("Project overview", text("Reusable layout with a title and arbitrary child content.")),
        Component::Alert => alert(state.label.clone(), "This is an example message. Use a meaningful status title.", state.variant),
    }
}

fn properties(state: &State) -> Element<'_, Message> {
    let mut controls = column![].spacing(SPACE_SM);
    if matches!(state.selected, Component::Button | Component::Badge | Component::Alert) {
        controls = controls.push(input_field("Label", "Component label", &state.label, Message::Label));
        controls = controls.push(text("Variant"));
        for variant in [Variant::Primary, Variant::Secondary, Variant::Success, Variant::Danger] {
            let marker = if state.variant == variant { "[x] " } else { "[ ] " };
            controls = controls.push(button(text(format!("{marker}{variant:?}"))).on_press(Message::Variant(variant)));
        }
    }
    match state.selected {
        Component::Button => {
            controls = controls.push(text("Size"));
            for size in [Size::Small, Size::Medium, Size::Large] {
                let marker = if state.size == size { "[x] " } else { "[ ] " };
                controls = controls.push(button(text(format!("{marker}{size:?}"))).on_press(Message::Size(size)));
            }
            controls = controls.push(checkbox(state.enabled).label("Enabled").on_toggle(Message::Enabled));
        }
        Component::TextInput => controls = controls.push(text(format!("Value: {}", state.input))),
        Component::Checkbox => controls = controls.push(text(format!("Checked: {}", state.checked))),
        Component::Slider | Component::Progress => {
            controls = controls.push(text(format!("Value: {:.0}%", state.value)));
            controls = controls.push(slider(0.0..=100.0, state.value, Message::Value));
        }
        Component::Card => controls = controls.push(text("Title and body are supplied by the caller.")),
        Component::Badge | Component::Alert => {}
    }
    controls.into()
}

fn snippet(state: &State) -> String {
    let label = format!("{:?}", state.label);
    let variant = format!("Variant::{:?}", state.variant);
    match state.selected {
        Component::Button => format!("use studio_ui::{{action_button, Size, Variant}};\n\naction_button(\n    {label},\n    {variant},\n    Size::{:?},\n    {},\n)", state.size, if state.enabled { "Some(Message::Clicked)" } else { "None" }),
        Component::TextInput => "use studio_ui::input_field;\n\ninput_field(\n    \"Project name\", \"Enter a name\",\n    &state.input, Message::Input,\n)".into(),
        Component::Checkbox => "use studio_ui::check_field;\n\ncheck_field(\n    \"Enable notifications\", state.checked,\n    Message::Checked,\n)".into(),
        Component::Slider => "use studio_ui::range_slider;\n\nrange_slider(\n    \"Volume\", state.value, Message::Value,\n)".into(),
        Component::Progress => format!("use studio_ui::progress;\n\nprogress(\"Download\", {:.1})", state.value),
        Component::Badge => format!("use studio_ui::{{badge, Variant}};\n\nbadge({label}, {variant})"),
        Component::Card => "use iced::widget::text;\nuse studio_ui::card;\n\ncard(\"Project overview\", text(\"Reusable layout\"))".into(),
        Component::Alert => format!("use studio_ui::{{alert, Variant}};\n\nalert(\n    {label},\n    \"This is an example message. Use a meaningful status title.\",\n    {variant},\n)"),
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
            state.selected = component;
            assert!(snippet(&state).contains("studio_ui::"));
        }
    }

    #[test]
    fn reset_preserves_selection_and_theme() {
        let mut state = State::default();
        let _ = update(&mut state, Message::Select(Component::Progress));
        let _ = update(&mut state, Message::ToggleTheme);
        let _ = update(&mut state, Message::Value(20.0));
        let _ = update(&mut state, Message::Reset);
        assert_eq!(state.selected, Component::Progress);
        assert_eq!(state.mode, Mode::Dark);
        assert_eq!(state.value, 65.0);
    }
}
