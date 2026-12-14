//! 0952 RaiseHand: hands up, in the order raised: the count on a lamp, each student with how long they have waited, a key to call on the next one, and a key to lower them all. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, IndicatorVariant, ListVariant, Size, StackVariant, button, indicator, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RaiseHand`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RaiseHandProps {
    /// Who has a hand up, first raised first.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// How long each has waited.
    #[prop(default)]
    pub waits: Prop<Vec<SharedString>>,
    /// Rows or numbered.
    #[prop(default)]
    pub variant: Prop<RaiseHandVariant>,
}

/// The looks of [`RaiseHand`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RaiseHandVariant {
    /// Rows.
    #[default]
    Rows,
    /// Numbered.
    Index,
}

/// What a [`RaiseHand`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RaiseHandEvent {
    /// A student was called on.
    #[args(student)]
    Call(u32),
    /// All hands were lowered.
    Clear,
}

/// hands up, in the order raised: the count on a lamp, each student with how long they have waited, a key to call on the next one, and a key to lower them all.
#[component]
pub fn RaiseHand(props: RaiseHandProps, cx: Scope<RaiseHandEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let queue = signal(Vec::<(SharedString, SharedString)>::new());
            effect(move || queue.set(props.names.with(|n| props.waits.with(|w| n.iter().cloned().zip(w.iter().cloned().chain(std::iter::repeat(SharedString::default()))).collect()))));
            let call = move |i: u32| { cx.emit(RaiseHandEvent::Call(i)); queue.update(|q| { if (i as usize) < q.len() { q.remove(i as usize); } }) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            indicator().label(copy::RH_COUNT()).count(Prop::bind(move || queue.with(|q| q.len() as u32))).max(99).announce(copy::RH_ANNOUNCE()).variant(IndicatorVariant::Count)
                        )
                        .child(
                            button().label(copy::RH_NEXT()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || queue.with(|q| q.is_empty()))).on_press(move || call(0))
                        )
                        .child(
                            button().label(copy::RH_CLEAR()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || { queue.set(Vec::new()); cx.emit(RaiseHandEvent::Clear) })
                        )
                )
                .child(
                    list().label(copy::RH_LABEL()).empty(copy::RH_EMPTY())
                        .items(Prop::bind(move || queue.with(|q| q.iter().map(|x| x.0.clone()).collect::<Vec<_>>())))
                        .descriptions(Prop::bind(move || queue.with(|q| q.iter().map(|x| x.1.clone()).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { RaiseHandVariant::Rows => ListVariant::Rows, RaiseHandVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| call(*i))
                )
        })
    })
}
