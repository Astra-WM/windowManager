use iced::{
    widget::{button, row, text},
    Element, Length,
};

use crate::{
    app::Message,
    hyprland::{ActiveWorkspace, Workspace},
    theme,
};

pub fn view(
    workspaces: &[Workspace],
    active: Option<&ActiveWorkspace>,
) -> Element<'static, Message> {
    let mut items = row![]
        .spacing(8)
        .width(Length::Shrink);

    for workspace in workspaces {
        let selected = active
            .map(|active| active.id == workspace.id)
            .unwrap_or(false);

        let label = if selected {
            format!("● {}", workspace.name)
        } else {
            workspace.name.clone()
        };

        let id = workspace.id;

        let button = button(text(label).size(14))
            .padding([10, 16])
            .on_press(Message::WorkspaceClicked(id));

        items = items.push(button);
    }

    items.into()
}
