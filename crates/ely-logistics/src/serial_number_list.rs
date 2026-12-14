//! 0744 SerialNumberList: serial numbers captured for a line: each scan a chip, the count against what is due on cells, a repeated serial refused with a note. (compose ad5a89da)

use ely_nsh_base::{CalloutVariant, CounterVariant, StackVariant, TagInputVariant, TextVariant, callout, counter, stack, tag_input, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SerialNumberList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SerialNumberListProps {
    /// The serials captured.
    #[prop(default)]
    pub serials: Prop<Vec<SharedString>>,
    /// How many are due.
    #[prop(default)]
    pub expected: Prop<u32>,
    /// Outlined or ink chips.
    #[prop(default)]
    pub variant: Prop<SerialNumberListVariant>,
}

/// The looks of [`SerialNumberList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SerialNumberListVariant {
    /// Outlined chips.
    #[default]
    Outline,
    /// Ink chips.
    Ink,
}

/// What a [`SerialNumberList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SerialNumberListEvent {
    /// The serials changed.
    #[args(serials)]
    Change(Vec<String>),
}

/// serial numbers captured for a line: each scan a chip, the count against what is due on cells, a repeated serial refused with a note.
#[component]
pub fn SerialNumberList(props: SerialNumberListProps, cx: Scope<SerialNumberListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let list = signal(Vec::<SharedString>::new());
            effect(move || list.set(props.serials.get()));
            let repeat = signal(String::new());
            let note = dynamic(move || if repeat.with(|r| r.is_empty()) { stack().into_element() } else {
                callout().title(copy::SR_REPEAT()).body(repeat.get()).variant(CalloutVariant::Warning).into_element() });
            let report = move || cx.emit(SerialNumberListEvent::Change(list.with(|l| l.iter().map(|s| s.to_string()).collect())));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            counter().label(copy::SR_COUNT()).value(Prop::bind(move || list.with(|l| l.len()) as u32)).places(3).variant(CounterVariant::Cells)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::SR_DUE().replace("{n}", &props.expected.get().to_string())))).variant(TextVariant::Muted)
                        )
                )
                .child(
                    tag_input().label(copy::SR_LABEL()).tags(Prop::bind(move || list.get())).add(copy::SR_ADD()).placeholder(copy::SR_PLACEHOLDER()).remove(copy::SR_REMOVE())
                        .variant(Prop::bind(move || match props.variant.get() { SerialNumberListVariant::Outline => TagInputVariant::Outline, SerialNumberListVariant::Ink => TagInputVariant::Ink }))
                        .on_add(move |s: &String| { let s = s.trim().to_string(); if list.with(|l| l.iter().any(|x| x.as_ref() == s)) { repeat.set(s) } else { repeat.set(String::new()); list.update(|l| l.push(s.into())); report() } })
                        .on_remove(move |i: &u32| { list.update(|l| if (*i as usize) < l.len() { l.remove(*i as usize); }); report() })
                )
                .child(
                    note
                )
        })
    })
}
