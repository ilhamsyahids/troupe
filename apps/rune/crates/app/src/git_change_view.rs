//! How the Changes lists show (`lib/git-changes-view.ts`): flat or as a folder tree, kept
//! for this device as React keeps it in localStorage; and which sections and folders are
//! shut, per surface and for the session, as each React list keeps its own.

use model::git::tree::ViewMode;
use rune::El;
use serde_json::{Value, json};
use theme::Tokens;
use troupe_protocol::ws::WsRequestType;
use ui::git::glyph;

use crate::State;
use crate::sync::{CLOSED, Pending};

/// This device's Changes layout (`termul.gitChangesViewMode` in React's localStorage):
/// `list` or `tree`.
pub(crate) const VIEW_KEY: &str = "git/changes-view-mode";

#[derive(Debug, Default)]
pub struct SavedChangesView {
    pub mode: ViewMode,
    read: Read,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Read {
    #[default]
    Unasked,
    Asked,
    /// Read, chosen here, or unreadable: a later reply changes nothing.
    Settled,
}

/// The key of a shut section (`folder` `None`) or a shut folder in `surface`'s list.
pub(crate) fn collapse_key(surface: &str, staged: bool, folder: Option<&str>) -> String {
    let section = if staged { "staged" } else { "unstaged" };
    match folder {
        Some(folder) => format!("{surface}\u{0}{section}\u{0}{folder}"),
        None => format!("{surface}\u{0}{section}"),
    }
}

impl State {
    /// The saved layout is read once, as the Changes panel first polls.
    pub(crate) fn read_changes_view(&mut self) {
        let down = crate::connection::link_is_down(&self.status);
        if down || self.git.changes_view.read != Read::Unasked {
            return;
        }
        self.git.changes_view.read = Read::Asked;
        let key = self.device_key(VIEW_KEY);
        self.call(WsRequestType::StoreRead, json!({ "key": key }), Pending::ReadChangesView);
    }

    pub(crate) fn changes_view_loaded(&mut self, saved: Option<Value>) {
        if self.git.changes_view.read != Read::Asked {
            return;
        }
        self.git.changes_view.read = Read::Settled;
        self.git.changes_view.mode = ViewMode::parse(saved.as_ref().and_then(Value::as_str));
    }

    /// A lost read is asked again on the next link; any other failure keeps the list.
    pub(crate) fn changes_view_unread(&mut self, code: &str) {
        log::warn!("[git] reading the changes layout failed: {code}");
        if self.git.changes_view.read == Read::Asked {
            self.git.changes_view.read = if code == CLOSED { Read::Unasked } else { Read::Settled };
        }
    }

    /// The View as Tree / View as List toggle: every Changes list switches and the choice is saved.
    pub(crate) fn toggle_changes_view(&mut self) {
        let mode = self.git.changes_view.mode.toggled();
        self.git.changes_view.read = Read::Settled;
        self.git.changes_view.mode = mode;
        self.write(VIEW_KEY, Value::from(mode.as_str()), Pending::Write(VIEW_KEY.to_owned()));
        log::info!("[git] changes layout changed to {}", mode.as_str());
    }

    pub(crate) fn git_collapsed(&self, key: &str) -> bool {
        self.git.collapsed.contains(key)
    }

    /// Open a shut section or folder, or shut an open one.
    pub(crate) fn toggle_git_collapsed(&mut self, key: String) {
        if !self.git.collapsed.remove(&key) {
            self.git.collapsed.insert(key);
        }
    }
}

/// The header button that switches the Changes lists between a flat list and a tree: it
/// shows the layout a press switches to, as VS Code's does.
pub(crate) fn view_toggle(s: &State, t: &'static Tokens, in_tab: bool) -> El {
    let (name, label) = match s.git.changes_view.mode {
        ViewMode::List => ("FolderOpen", "View as tree"),
        ViewMode::Tree => ("List", "View as list"),
    };
    ui::base::panel_styles::panel_icon_button(t, glyph(name), label.to_owned())
        .key(if in_tab { "git-tab-view-toggle" } else { "git-view-toggle" })
        .on_press(|s: &mut State| s.toggle_changes_view())
}
