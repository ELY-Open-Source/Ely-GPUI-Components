//! Ely's collaboration components for GPUI: presence, remote cursors, comments, reactions, suggested changes and sharing.
#![deny(missing_docs)]

use ely_core::{
    buttons, data_display, feedback, forms, i18n, menus, overlays, primitives, theme, typography,
};
pub(crate) use ely_core::{error, info, logged_enum};
use ely_documents as documents;

mod annotate;
mod comments;
mod edit;
mod peers;
mod reactions;
mod remote;
mod share;
mod sidebar;
#[cfg(all(test, feature = "test-support"))]
mod tests;
mod track;

pub use annotate::{AnnotatedText, Annotation};
pub use comments::{Comment, CommentMarker, CommentThread, Reply, Thread};
pub use peers::{FollowMode, LiveIndicator, Peer, PresenceAvatars};
pub use reactions::{Reaction, ReactionPicker, Reactions, toggled};
pub use remote::{RemoteCursor, RemoteSelection};
pub use share::{AccessList, InviteInput, LinkAccess, Member, PermissionSelect, Role, ShareDialog};
pub use sidebar::CommentSidebar;
pub use track::{Decision, EditMode, Suggestion, SuggestionMode, TrackChanges, accept, suggested};
