//! 1124 NotificationSettings: which events notify by which channel: a channel picked at the top, the events ticked for it, and how often a digest gathers the rest. (compose ffc44666)

use ely_nsh_base::{CheckboxGroupVariant, Size, StackVariant, checkbox_group, radio_group, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`NotificationSettings`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct NotificationSettingsProps {
    /// The channels.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// The events that can notify.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// What each event is.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// The events on for each channel.
    #[prop(default)]
    pub on: Prop<Vec<Vec<u32>>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<NotificationSettingsVariant>,
}

/// The looks of [`NotificationSettings`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum NotificationSettingsVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`NotificationSettings`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum NotificationSettingsEvent {
    /// A channel's events changed.
    #[args(channel, events)]
    Change(u32, Vec<u32>),
    /// The digest moved: 0 off, 1 daily, 2 weekly.
    #[args(every)]
    Digest(u32),
}

/// which events notify by which channel: a channel picked at the top, the events ticked for it, and how often a digest gathers the rest.
#[component]
pub fn NotificationSettings(props: NotificationSettingsProps, cx: Scope<NotificationSettingsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let channel = signal(0u32);
            let picked = signal(None::<Vec<Vec<u32>>>);
            let digest = signal(1u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let all = move || picked.get().unwrap_or_else(|| props.on.get());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::NS_CHANNELS()).items(props.channels).current(Prop::bind(move || channel.get())).size(Size::Small).on_change(move |i: &u32| channel.set(*i))
                        .counts(Prop::bind(move || all().iter().map(|v| SharedString::from(v.len().to_string())).collect::<Vec<_>>()))
                )
                .child(
                    checkbox_group().label(copy::NS_EVENTS()).items(props.events).hints(props.hints).size(Size::Small)
                        .value(Prop::bind(move || props.events.with(|e| all().get(channel.get() as usize).cloned().unwrap_or_default().into_iter().filter_map(|i| e.get(i as usize).cloned()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { NotificationSettingsVariant::List => CheckboxGroupVariant::List, NotificationSettingsVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { let ids: Vec<u32> = props.events.with(|e| e.iter().enumerate().filter(|(_, x)| v.iter().any(|s| s.as_str() == x.as_ref())).map(|(i, _)| i as u32).collect()); let mut a = all(); let c = channel.get() as usize; if a.len() <= c { a.resize(c + 1, Vec::new()) } a[c] = ids.clone(); picked.set(Some(a)); cx.emit(NotificationSettingsEvent::Change(channel.get(), ids)) })
                )
                .child(
                    radio_group().label(copy::NS_DIGEST()).items(split(copy::NS_DIGESTS())).value(Prop::bind(move || digest.get())).size(Size::Small).on_change(move |i: &u32| { digest.set(*i); cx.emit(NotificationSettingsEvent::Digest(*i)) })
                )
        })
    })
}
