use gpui::{Action, Context, Div};

use crate::{
    chat_sidebar, explorer,
    menu::{ToggleChat, ToggleFiles, ToggleGit},
    reveal::Frame,
    sidebar::Header,
    source_control,
    workspace::Workspace,
};

const FILES: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/files.svg");
const BRANCH: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/git-branch.svg");
const MESSAGE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/message.svg");

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pane {
    Chats,
    Files,
    Git,
}

impl Pane {
    pub const ALL: [Self; 3] = [Self::Files, Self::Git, Self::Chats];

    pub fn label(self) -> &'static str {
        match self {
            Self::Chats => "Chats",
            Self::Files => "Explorer",
            Self::Git => "Git",
        }
    }

    pub fn action(self) -> Box<dyn Action> {
        match self {
            Self::Chats => Box::new(ToggleChat),
            Self::Files => Box::new(ToggleFiles),
            Self::Git => Box::new(ToggleGit),
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Chats => "chats",
            Self::Files => "files",
            Self::Git => "git",
        }
    }

    pub fn icon(self) -> &'static [u8] {
        match self {
            Self::Chats => MESSAGE,
            Self::Files => FILES,
            Self::Git => BRANCH,
        }
    }

    pub fn render(
        self,
        workspace: &Workspace,
        header: Header,
        frame: Frame,
        cx: &mut Context<Workspace>,
    ) -> Div {
        match self {
            Self::Chats => chat_sidebar::render(workspace, header, cx),
            Self::Files => explorer::render(workspace, header, frame, cx),
            Self::Git => source_control::render(workspace, header, cx),
        }
    }
}
