//! 2060 PushNotificationComposer: writing a push alert: the title and text within their limits, who gets it, when it goes, a preview as it lands on a phone, and a send key. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, NotificationVariant, RadioGroupVariant, Size, StackVariant, TextAreaVariant, button, date_picker, notification, radio_group, stack, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PushNotificationComposer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PushNotificationComposerProps {
    /// The app the alert comes from.
    #[prop(default)]
    pub app: Prop<SharedString>,
    /// Who it can go to.
    #[prop(default)]
    pub audiences: Prop<Vec<SharedString>>,
    /// How many each audience holds.
    #[prop(default)]
    pub reach: Prop<Vec<u32>>,
    /// A card or a row preview.
    #[prop(default)]
    pub variant: Prop<PushNotificationComposerVariant>,
}

/// The looks of [`PushNotificationComposer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PushNotificationComposerVariant {
    /// A card preview.
    #[default]
    Card,
    /// A row preview.
    Row,
}

/// What a [`PushNotificationComposer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PushNotificationComposerEvent {
    /// The alert was sent.
    #[args(title, audience)]
    Send(String, u32),
    /// The alert was scheduled.
    #[args(when)]
    Schedule(String),
}

/// writing a push alert: the title and text within their limits, who gets it, when it goes, a preview as it lands on a phone, and a send key.
#[component]
pub fn PushNotificationComposer(props: PushNotificationComposerProps, cx: Scope<PushNotificationComposerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let title = signal(SharedString::default());
            let words = signal(SharedString::default());
            let audience = signal(0u32);
            let when = signal(SharedString::default());
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::PN_TITLE()).placeholder(copy::PN_TITLE_HINT()).value(Prop::bind(move || title.get())).size(Size::Small)
                        .hint(Prop::bind(move || SharedString::from(copy::PN_LENGTH().replace("{n}", &title.get().chars().count().to_string()))))
                        .on_change(move |v: &String| title.set(v.clone().into()))
                )
                .child(
                    text_area().label(copy::PN_TEXT()).placeholder(copy::PN_TEXT_HINT()).value(Prop::bind(move || words.get())).max(120u32).variant(TextAreaVariant::Fixed)
                        .on_change(move |v: &String| words.set(v.clone().into()))
                )
                .child(
                    radio_group().label(copy::PN_AUDIENCE()).items(props.audiences).value(Prop::bind(move || audience.get())).variant(RadioGroupVariant::List).size(Size::Small)
                        .meta(Prop::bind(move || props.reach.with(|r| r.iter().map(|n| SharedString::from(copy::PN_REACH().replace("{n}", &n.to_string()))).collect::<Vec<_>>())))
                        .on_change(move |i: &u32| audience.set(*i))
                )
                .child(
                    date_picker().label(copy::PN_WHEN()).value(Prop::bind(move || when.get())).keys(split(copy::PN_KEYS())).weekdays(split(copy::PN_WEEKDAYS())).months(split(copy::PN_MONTHS())).variant(DatePickerVariant::Time).size(Size::Small)
                        .on_change(move |v: &String| when.set(v.clone().into()))
                )
                .child(
                    notification().title(Prop::bind(move || title.get())).body(Prop::bind(move || words.get())).time(props.app).actions(Vec::<SharedString>::new()).dismiss("").unread(copy::PN_UNREAD()).lit(true)
                        .variant(Prop::bind(move || match props.variant.get() { PushNotificationComposerVariant::Card => NotificationVariant::Card, PushNotificationComposerVariant::Row => NotificationVariant::Row }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::PN_SCHEDULE()).variant(ButtonVariant::Outline).disabled(Prop::bind(move || when.get().is_empty()))
                                .on_press(move || cx.emit(PushNotificationComposerEvent::Schedule(when.get_untracked().to_string())))
                        )
                        .child(
                            button().label(copy::PN_SEND()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || title.get().is_empty()))
                                .on_press(move || cx.emit(PushNotificationComposerEvent::Send(title.get_untracked().to_string(), audience.get_untracked())))
                        )
                )
        })
    })
}
