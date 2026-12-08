use chrono::Local;

use iced::{
    widget::{button, column, container, row, text},
    Alignment, Element, Length,
};

use crate::{
    app::{Astra, Message},
    components::workspaces,
    theme,
};

pub fn view(state: &Astra) -> Element<'_, Message> {
    let clock = Local::now().format("%H:%M").to_string();

    let logo = text("✦ ASTRA")
        .size(19)
        .color(theme::PRIMARY);

    let workspace_list = workspaces::view(
        &state.workspaces,
        state.active_workspace.as_ref(),
    );

    let status = text(
        state.error.as_deref().unwrap_or("HYPRLAND CONNECTED")
    )
    .size(11)
    .color(theme::SECONDARY_TEXT);

    let refresh = button(text("↻").size(20))
        .padding(8)
        .on_press(Message::Refresh);

    let right = row![
        status,
        text(clock).size(16).color(theme::TEXT),
        refresh
    ]
    .spacing(18)
    .align_y(Alignment::Center);

    let content = row![
        logo,
        workspace_list,
        iced::widget::Space::new()
            .width(Length::Fill),
        right
    ]
    .spacing(24)
    .align_y(Alignment::Center);

    container(
        column![content]
            .padding(14)
    )
    .width(Length::Fill)
    .style(|_| iced::widget::container::Style {
        background: Some(theme::SURFACE.into()),
        text_color: Some(theme::TEXT),
        border: iced::Border {
            radius: 18.0.into(),
            ..Default::default()
        },
        ..Default::default()
    })
    .into()
}
