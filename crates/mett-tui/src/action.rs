//! Named user actions: the Command pattern (`docs/DESIGN.md` §5.3).
//!
//! Every user-visible operation is an [`Action`] with a mutt-style name, such
//! as `next-entry`. Keys map to actions through a [`crate::keymap::Keymap`],
//! so bindings, macros and the help line all work in terms of actions.

/// Defines [`Action`] together with its names and descriptions, so the
/// three can't drift apart.
macro_rules! actions {
    ($($variant:ident => $name:literal, $description:literal;)*) => {
        /// A user-visible operation.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum Action {
            $(
                #[doc = $description]
                $variant,
            )*
            /// Go to the tab of the account with this number (1 to 9).
            Account(u8),
        }

        impl Action {
            /// Every action.
            pub const ALL: &[Action] = &[
                $(Action::$variant,)*
                Action::Account(1),
                Action::Account(2),
                Action::Account(3),
                Action::Account(4),
                Action::Account(5),
                Action::Account(6),
                Action::Account(7),
                Action::Account(8),
                Action::Account(9),
            ];

            /// The mutt-style function name, as used in `bind` (without the
            /// angle brackets).
            pub fn name(self) -> &'static str {
                match self {
                    $(Action::$variant => $name,)*
                    Action::Account(number) => account(number).0,
                }
            }

            /// A short description, for help screens.
            pub fn description(self) -> &'static str {
                match self {
                    $(Action::$variant => $description,)*
                    Action::Account(number) => account(number).1,
                }
            }

            /// Looks an action up by its mutt-style name.
            pub fn from_name(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|a| a.name() == name)
            }
        }
    };
}

/// The name and description of the action that goes to the tab of account
/// `number` (1 to 9).
fn account(number: u8) -> (&'static str, &'static str) {
    const ACCOUNTS: [(&str, &str); 9] = [
        ("account-1", "Go to the first account's tab"),
        ("account-2", "Go to the second account's tab"),
        ("account-3", "Go to the third account's tab"),
        ("account-4", "Go to the fourth account's tab"),
        ("account-5", "Go to the fifth account's tab"),
        ("account-6", "Go to the sixth account's tab"),
        ("account-7", "Go to the seventh account's tab"),
        ("account-8", "Go to the eighth account's tab"),
        ("account-9", "Go to the ninth account's tab"),
    ];
    usize::from(number)
        .checked_sub(1)
        .and_then(|index| ACCOUNTS.get(index))
        .copied()
        .unwrap_or(("account", "Go to an account's tab"))
}

actions! {
    Quit => "quit", "Quit mett";
    NextEntry => "next-entry", "Move to the next entry";
    PreviousEntry => "previous-entry", "Move to the previous entry";
    FirstEntry => "first-entry", "Move to the first entry";
    LastEntry => "last-entry", "Move to the last entry";
    NextPage => "next-page", "Move to the next page";
    PreviousPage => "previous-page", "Move to the previous page";
    DisplayMessage => "display-message", "Display the selected message";
    Exit => "exit", "Leave the current menu";
    NextLine => "next-line", "Scroll down one line";
    PreviousLine => "previous-line", "Scroll up one line";
    OpenBrowser => "open-browser", "Open the sign-in page in a browser";
    Retry => "retry", "Try signing in again";
    CopyLink => "copy-link", "Copy the sign-in link or code to the clipboard";
    Mail => "mail", "Compose a new message";
    Reply => "reply", "Reply to the message";
    GroupReply => "group-reply", "Reply to all recipients";
    Forward => "forward-message", "Forward the message";
    SendMessage => "send-message", "Send the message";
    PostponeMessage => "postpone-message", "Save the message to send later";
    EditMessage => "edit-message", "Edit the message";
    EditTo => "edit-to", "Edit the To: list";
    EditCc => "edit-cc", "Edit the Cc: list";
    EditBcc => "edit-bcc", "Edit the Bcc: list";
    EditSubject => "edit-subject", "Edit the subject";
    DeleteMessage => "delete-message", "Mark the message for deletion";
    UndeleteMessage => "undelete-message", "Unmark the message for deletion";
    SyncMailbox => "sync-mailbox", "Purge the messages marked for deletion";
    FlagMessage => "flag-message", "Toggle the message's follow-up flag";
    ToggleNew => "toggle-new", "Toggle whether the message is new";
    SaveMessage => "save-message", "Move the message to another folder";
    CopyMessage => "copy-message", "Copy the message to another folder";
    ChangeFolder => "change-folder", "Open another folder";
    BrowseMailboxes => "browse-mailboxes", "Choose a folder from a list";
    ToggleMailboxes => "toggle-mailboxes", "Switch between the mailboxes and every folder";
    NextThread => "next-thread", "Move to the next thread";
    PreviousThread => "previous-thread", "Move to the previous thread";
    CollapseThread => "collapse-thread", "Collapse or uncollapse the current thread";
    CollapseAll => "collapse-all", "Collapse or uncollapse every thread";
    Query => "query", "Find addresses with query_command or the directory";
    CreateAlias => "create-alias", "Save the sender as an alias";
    RecallMessage => "recall-message", "Recall a postponed message";
    ViewAttachments => "view-attachments", "Show the message's attachments";
    ViewAttach => "view-attach", "View the attachment";
    SaveEntry => "save-entry", "Save the attachment to a file";
    AttachFile => "attach-file", "Attach a file to the message";
    DetachFile => "detach-file", "Take the attached file off the message";
    ToggleLinks => "toggle-links", "Show or hide the URLs of the message's links";
    AcceptInvite => "accept-invite", "Accept the meeting the message invites to";
    TentativeInvite => "tentative-invite", "Tentatively accept the meeting the message invites to";
    DeclineInvite => "decline-invite", "Decline the meeting the message invites to";
    RemoveCancelledEvent => "remove-cancelled-event", "Remove the cancelled meeting from your calendar";
    NextAccount => "next-account", "Go to the next account's tab";
    PreviousAccount => "previous-account", "Go to the previous account's tab";
    Search => "search", "Search with a pattern (in the pager, the text)";
    SearchNext => "search-next", "Find the next match of the last search";
    Limit => "limit", "Show only the messages matching a pattern";
    SidebarFocus => "sidebar-focus", "Move the keys to the sidebar, or back";
    SidebarFirst => "sidebar-first", "Move the sidebar's highlight to the first mailbox";
    SidebarLast => "sidebar-last", "Move the sidebar's highlight to the last mailbox";
    SidebarNext => "sidebar-next", "Move the sidebar's highlight to the next mailbox";
    SidebarNextNew => "sidebar-next-new", "Move the sidebar's highlight to the next mailbox with new mail";
    SidebarOpen => "sidebar-open", "Open the mailbox highlighted in the sidebar";
    SidebarPageDown => "sidebar-page-down", "Scroll the sidebar down a page";
    SidebarPageUp => "sidebar-page-up", "Scroll the sidebar up a page";
    SidebarPrev => "sidebar-prev", "Move the sidebar's highlight to the previous mailbox";
    SidebarPrevNew => "sidebar-prev-new", "Move the sidebar's highlight to the previous mailbox with new mail";
    SidebarToggleVisible => "sidebar-toggle-visible", "Show or hide the sidebar";
    Help => "help", "Show the key bindings";
    EnterCommand => "enter-command", "Run a mettrc command";
    Noop => "noop", "Do nothing (unbinds a key)";
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique_and_round_trip() {
        for action in Action::ALL {
            assert_eq!(Action::from_name(action.name()), Some(*action));
            let same_name = Action::ALL.iter().filter(|a| a.name() == action.name());
            assert_eq!(same_name.count(), 1, "duplicate name {}", action.name());
        }
        assert_eq!(Action::from_name("no-such-function"), None);
    }
}
