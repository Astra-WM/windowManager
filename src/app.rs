use crate::hyprland::{self, ActiveWorkspace, Workspace};

#[derive(Debug, Clone)]
pub enum Message {
    Refresh,
    WorkspaceClicked(i32),
    WorkspacesLoaded(Result<Vec<Workspace>, String>),
    ActiveWorkspaceLoaded(Result<ActiveWorkspace, String>),
    WorkspaceChanged(Result<(), String>),
}

pub struct Astra {
    pub workspaces: Vec<Workspace>,
    pub active_workspace: Option<ActiveWorkspace>,
    pub error: Option<String>,
}

impl Default for Astra {
    fn default() -> Self {
        Self {
            workspaces: Vec::new(),
            active_workspace: None,
            error: None,
        }
    }
}

pub fn update(state: &mut Astra, message: Message) -> iced::Task<Message> {
    match message {
        Message::Refresh => {
            return iced::Task::batch([
                iced::Task::perform(
                    async { hyprland::get_workspaces() },
                    Message::WorkspacesLoaded,
                ),
                iced::Task::perform(
                    async { hyprland::get_active_workspace() },
                    Message::ActiveWorkspaceLoaded,
                ),
            ]);
        }

        Message::WorkspacesLoaded(result) => match result {
            Ok(workspaces) => state.workspaces = workspaces,
            Err(error) => state.error = Some(error),
        },

        Message::ActiveWorkspaceLoaded(result) => match result {
            Ok(workspace) => state.active_workspace = Some(workspace),
            Err(error) => state.error = Some(error),
        },

        Message::WorkspaceClicked(id) => {
            return iced::Task::perform(
                async move { hyprland::switch_workspace(id) },
                Message::WorkspaceChanged,
            );
        }

        Message::WorkspaceChanged(result) => {
            if let Err(error) = result {
                state.error = Some(error);
            }

            return iced::Task::done(Message::Refresh);
        }
    }

    iced::Task::none()
}
