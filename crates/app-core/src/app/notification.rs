//! `Mode::Notification`'s data: the notice on screen. The handlers and the
//! one writer, `App::show_next_notification`, are in `lifecycle.rs`.

use feral_processes_engine::notifications::Notification;

/// The notification on screen. Opened only from `Mode::Playing`, so nothing
/// else can interrupt a flow, and dropped by whichever `go` closes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NotificationScreen {
    pub note: Notification,
}
