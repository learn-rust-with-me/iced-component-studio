use iced::{
    Element,
    widget::{column, text},
};
use studio_ui::{Mode, Size, Variant, action_button, card, check_field, studio_theme};

#[derive(Default)]
struct State {
    clicks: u32,
    enabled: bool,
}

#[derive(Debug, Clone)]
enum Message {
    Toggle(bool),
    Clicked,
}

fn main() -> iced::Result {
    iced::application(State::default, update, view)
        .title("Studio UI consumer")
        .theme(|_: &State| studio_theme(Mode::Light))
        .run()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::Toggle(enabled) => state.enabled = enabled,
        Message::Clicked => {
            if state.enabled {
                state.clicks = state.clicks.saturating_add(1);
            }
        }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    card(
        "Consumer example",
        column![
            check_field("Enable action", state.enabled, Message::Toggle),
            action_button(
                "Save",
                Variant::Primary,
                Size::Medium,
                state.enabled.then_some(Message::Clicked)
            ),
            text(format!("Clicks: {}", state.clicks)),
        ]
        .spacing(12),
    )
}
