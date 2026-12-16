//! 2456 AlertBroadcast: issuing a public warning: the warning level, the areas it covers, the message, the channels to send on, and a confirm before sending. (compose 5fb7f096)

use ely_nsh_base::{ChipSelectVariant, FormVariant, InlineConfirmVariant, SegmentedControlVariant, checkbox_group, chip_select, form, inline_confirm, segmented_control, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlertBroadcast`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlertBroadcastProps {
    /// The areas that can be warned.
    #[prop(default)]
    pub areas: Prop<Vec<SharedString>>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<AlertBroadcastVariant>,
}

/// The looks of [`AlertBroadcast`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlertBroadcastVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`AlertBroadcast`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertBroadcastEvent {
    /// The warning was sent.
    #[args(level, areas, message, channels)]
    Send(u32, Vec<String>, String, Vec<String>),
}

/// issuing a public warning: the warning level, the areas it covers, the message, the channels to send on, and a confirm before sending.
#[component]
pub fn AlertBroadcast(props: AlertBroadcastProps, cx: Scope<AlertBroadcastEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let level = signal(0u32);
            let picked = signal(Vec::<SharedString>::new());
            let words = signal(SharedString::default());
            let ways = signal(Vec::<SharedString>::new());
            let missing = move || if picked.with(|p| p.is_empty()) { copy::AB_NEED_AREA() } else if words.get().trim().is_empty() { copy::AB_NEED_TEXT() } else if ways.with(|w| w.is_empty()) { copy::AB_NEED_WAY() } else { SharedString::default() };
            let owned = |v: &Vec<SharedString>| v.iter().map(|x| x.to_string()).collect::<Vec<_>>();
            form().title(copy::AB_TITLE()).message(Prop::bind(move || SharedString::from(missing()))).invalid(Prop::bind(move || !missing().is_empty()))
                .variant(Prop::bind(move || match props.variant.get() { AlertBroadcastVariant::Sheet => FormVariant::Sheet, AlertBroadcastVariant::Bare => FormVariant::Bare }))
                .child(
                    segmented_control().label(copy::AB_LEVEL()).items(split(copy::AB_LEVELS())).value(Prop::bind(move || level.get())).variant(SegmentedControlVariant::Solid).on_change(move |i: &u32| level.set(*i))
                )
                .child(
                    chip_select().label(copy::AB_AREAS()).items(props.areas).value(Prop::bind(move || picked.get())).variant(ChipSelectVariant::Accent)
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
                .child(
                    text_area().label(copy::AB_TEXT()).value(Prop::bind(move || words.get())).placeholder(copy::AB_TEXT_HINT()).hint(copy::AB_TEXT_NOTE()).max(140).on_change(move |v: &String| words.set(SharedString::from(v.clone())))
                )
                .child(
                    checkbox_group().label(copy::AB_WAYS()).items(split(copy::AB_CHANNELS())).value(Prop::bind(move || ways.get()))
                        .on_change(move |v: &Vec<String>| ways.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
                .child(
                    inline_confirm().action(copy::AB_SEND()).prompt(copy::AB_ASK()).confirm(copy::AB_YES()).cancel(copy::AB_NO()).done(copy::AB_SENT()).variant(InlineConfirmVariant::Danger)
                        .on_confirm(move || if missing().is_empty() { cx.emit(AlertBroadcastEvent::Send(level.get(), picked.with(owned), words.get().to_string(), ways.with(owned))) })
                )
        })
    })
}
