//! 0699 ChannelSyncStatus: each sales channel with a lamp for its sync state, when it last synced, and a key to sync it now; a failed one names its error. (compose bb3b4726)

use ely_nsh_base::{LoadingButtonVariant, PanelVariant, RelativeTimeVariant, Size, StackVariant, StatusDotVariant, TextVariant, loading_button, panel, relative_time, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChannelSyncStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChannelSyncStatusProps {
    /// The channels.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// Each channel's state: 0 synced, 1 syncing, 2 failed, 3 paused.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// When each last synced, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub times: Prop<Vec<f64>>,
    /// Each channel's last error; empty when none.
    #[prop(default)]
    pub errors: Prop<Vec<SharedString>>,
    /// Inline or stamped times.
    #[prop(default)]
    pub variant: Prop<ChannelSyncStatusVariant>,
}

/// The looks of [`ChannelSyncStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChannelSyncStatusVariant {
    /// Inline times.
    #[default]
    Inline,
    /// Stamped times.
    Stamp,
}

/// What a [`ChannelSyncStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChannelSyncStatusEvent {
    /// A channel was synced.
    #[args(index)]
    Sync(u32),
}

/// each sales channel with a lamp for its sync state, when it last synced, and a key to sync it now; a failed one names its error.
#[component]
pub fn ChannelSyncStatus(props: ChannelSyncStatusProps, cx: Scope<ChannelSyncStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.channels.get().into_iter().enumerate().map(|(i, name)| {
                let state = props.states.with(|s| s.get(i).copied().unwrap_or_default());
                let error = props.errors.with(|e| e.get(i).cloned().unwrap_or_default());
                stack().variant(StackVariant::Column)
                    .child(stack().variant(StackVariant::Row)
                        .child(status_dot().label(SharedString::from(copy::CY_STATE().replace("{name}", &name).replace("{state}", &split(copy::CY_STATES()).get(state as usize).cloned().unwrap_or_default()))).size(Size::Small)
                            .variant([StatusDotVariant::Online, StatusDotVariant::Busy, StatusDotVariant::Offline, StatusDotVariant::Idle][state.min(3) as usize]))
                        .child(text().text(name).variant(TextVariant::Body))
                        .child(relative_time().time(props.times.with(|t| t.get(i).copied().unwrap_or_default())).label(copy::CY_LAST()).units(split(copy::CY_UNITS()))
                            .variant(match props.variant.get() { ChannelSyncStatusVariant::Inline => RelativeTimeVariant::Inline, ChannelSyncStatusVariant::Stamp => RelativeTimeVariant::Stamp }))
                        .child(loading_button().label(copy::CY_SYNC()).loading(state == 1).variant(LoadingButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(ChannelSyncStatusEvent::Sync(i as u32)))))
                    .child(if error.is_empty() { stack().into_element() } else { text().text(error).variant(TextVariant::Muted).into_element() })
            })).into_element());
            panel().title(copy::CY_TITLE()).variant(PanelVariant::Ruled)
                .child(rows)
        })
    })
}
