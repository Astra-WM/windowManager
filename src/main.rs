mod app;
mod components;
mod hyprland;
mod theme;

use app::{Astra, Message};
use iced::{
    time,
    widget::container,
    Element,
    Length,
    Subscription,
    Task,
    Theme,
};
use std::time::Duration;

fn update(
    state: &mut Astra,
    message: Message,
) -> Task<Message> {
    app::update(state, message)
}

fn view(state: &Astra) -> Element<'_, Message> {
    container(components::panel::view(state))
        .width(Length::Fill)
        .padding(8)
        .into()
}

fn subscription(_state: &Astra) -> Subscription<Message> {
    time::every(Duration::from_secs(2))
        .map(|_| Message::Refresh)
}

fn main() -> iced::Result {
    iced::application("Astra WM", update, view)
        .subscription(subscription)
        .theme(|_| Theme::Dark)
        .run_with(|| {
            (
                Astra::default(),
                Task::done(Message::Refresh),
            )
        })
}
