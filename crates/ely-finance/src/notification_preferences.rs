//! 0472 NotificationPreferences: which events reach which channels: a switch row per event and channel, quiet hours set at the foot. (compose b5d59089)

use ely_nsh_base::{PanelVariant, Size, StackVariant, SwitchVariant, TextVariant, panel, stack, switch, text, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NotificationPreferences`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NotificationPreferencesProps {
    /// Per event, the channels switched on.
    #[prop(default)]
    pub values: Prop<Vec<Vec<u32>>>,
    /// Quiet hours from and to, `HH:MM`.
    #[prop(default)]
    pub quiet: Prop<Vec<SharedString>>,
    /// Fill or dot switches.
    #[prop(default)]
    pub variant: Prop<NotificationPreferencesVariant>,
}

/// The looks of [`NotificationPreferences`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NotificationPreferencesVariant {
    /// Filled switches.
    #[default]
    Fill,
    /// Dot switches.
    Dot,
}

/// What a [`NotificationPreferences`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationPreferencesEvent {
    /// A switch flipped.
    #[args(event, channel, on)]
    Change(u32, u32, bool),
}

/// which events reach which channels: a switch row per event and channel, quiet hours set at the foot.
#[component]
pub fn NotificationPreferences(props: NotificationPreferencesProps, cx: Scope<NotificationPreferencesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { NotificationPreferencesVariant::Fill => SwitchVariant::Fill, NotificationPreferencesVariant::Dot => SwitchVariant::Dot };
            let channels = ely_nsh_base::copy::parts(copy::NP_CHANNELS()).into_iter().map(SharedString::from).collect::<Vec<_>>();
            let rows = dynamic(move || ely_nsh_base::copy::parts(copy::NP_EVENTS()).into_iter().enumerate().map(|(e, event)| {
                let switches = channels.iter().enumerate().map(|(c, channel)| switch().label(channel.clone()).hint(event.clone()).on(copy::NP_ON()).off(copy::NP_OFF()).variant(Prop::bind(look)).size(Size::Small)
                    .checked(Prop::bind(move || props.values.with(|v| v.get(e).is_some_and(|row| row.contains(&(c as u32))))))
                    .on_change(move |on: &bool| cx.emit(NotificationPreferencesEvent::Change(e as u32, c as u32, *on)))).collect::<Vec<_>>();
                stack().variant(StackVariant::Row).child(text().text(event).variant(TextVariant::Body)).children(switches)
            }).collect::<Vec<_>>());
            let time = move |i: usize| props.quiet.with(|q| q.get(i).cloned().unwrap_or_default());
            panel().title(copy::NP_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(rows)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            time_picker().label(copy::NP_QUIET_FROM()).value(Prop::bind(move || time(0))).size(Size::Small)
                        )
                        .child(
                            time_picker().label(copy::NP_QUIET_TO()).value(Prop::bind(move || time(1))).size(Size::Small)
                        )
                )
        })
    })
}
