//! 2070 PublishChecklist: the checks before a story goes out: each with a tick, how many are done, the ones still open called out, and a publish key that waits for the required ones. (compose 91068e5b)

use ely_nsh_base::{ButtonVariant, ProgressBarVariant, Size, StackVariant, button, checkbox, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PublishChecklist`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PublishChecklistProps {
    /// The checks.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The checks that must be done.
    #[prop(default)]
    pub required: Prop<Vec<u32>>,
    /// Fill or cell progress.
    #[prop(default)]
    pub variant: Prop<PublishChecklistVariant>,
}

/// The looks of [`PublishChecklist`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PublishChecklistVariant {
    /// Fill progress.
    #[default]
    Fill,
    /// Cell progress.
    Cells,
}

/// What a [`PublishChecklist`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PublishChecklistEvent {
    /// A check was ticked or cleared.
    #[args(item, done)]
    Check(u32, bool),
    /// The story was published.
    Publish,
}

/// the checks before a story goes out: each with a tick, how many are done, the ones still open called out, and a publish key that waits for the required ones.
#[component]
pub fn PublishChecklist(props: PublishChecklistProps, cx: Scope<PublishChecklistEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let done = signal(Vec::<u32>::new());
            let ready = move || props.required.with(|r| r.iter().all(|i| done.get().contains(i)));
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.items.get().into_iter().enumerate().map(move |(i, n)| { let need = props.required.with(|r| r.contains(&(i as u32)));
              checkbox().label(n).hint(if need { copy::PK_REQUIRED() } else { SharedString::default() }).checked(Prop::bind(move || done.get().contains(&(i as u32)))).size(Size::Small)
                .on_change(move |v: &bool| { let mut d = done.get_untracked(); d.retain(|x| *x != i as u32); if *v { d.push(i as u32) } done.set(d); cx.emit(PublishChecklistEvent::Check(i as u32, *v)) }) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().format(copy::PK_FORMAT())
                        .label(Prop::bind(move || SharedString::from(copy::PK_DONE().replace("{n}", &done.get().len().to_string()).replace("{total}", &props.items.with(|i| i.len()).to_string()))))
                        .value(Prop::bind(move || { let t = props.items.with(|i| i.len()); if t == 0 { 0.0 } else { done.get().len() as f64 / t as f64 * 100.0 } }))
                        .variant(Prop::bind(move || match props.variant.get() { PublishChecklistVariant::Fill => ProgressBarVariant::Fill, PublishChecklistVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    rows
                )
                .child(
                    button().label(copy::PK_PUBLISH()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || !ready())).on_press(move || cx.emit(PublishChecklistEvent::Publish))
                )
        })
    })
}
