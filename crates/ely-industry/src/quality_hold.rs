//! 2254 QualityHold: lots on quality hold: a warning with how many and why, each held lot to choose, and a key held to release the chosen lot. (compose 247baaca)

use ely_nsh_base::{AlertVariant, HoldButtonVariant, ListVariant, StackVariant, alert, hold_button, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QualityHold`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QualityHoldProps {
    /// Each lot on hold.
    #[prop(default)]
    pub lots: Prop<Vec<SharedString>>,
    /// Why each is held.
    #[prop(default)]
    pub reasons: Prop<Vec<SharedString>>,
    /// Rows or an index.
    #[prop(default)]
    pub variant: Prop<QualityHoldVariant>,
}

/// The looks of [`QualityHold`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QualityHoldVariant {
    /// Rows.
    #[default]
    Rows,
    /// An index.
    Index,
}

/// What a [`QualityHold`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QualityHoldEvent {
    /// A lot was released.
    #[args(lot)]
    Release(u32),
}

/// lots on quality hold: a warning with how many and why, each held lot to choose, and a key held to release the chosen lot.
#[component]
pub fn QualityHold(props: QualityHoldProps, cx: Scope<QualityHoldEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(u32::MAX);
            stack().variant(StackVariant::Column)
                .child(
                    alert().title(Prop::bind(move || SharedString::from(copy::QH_COUNT().replace("{n}", &props.lots.with(|l| l.len()).to_string())))).body(copy::QH_BODY()).variant(AlertVariant::Warning)
                )
                .child(
                    list().label(copy::QH_LOTS()).items(props.lots).descriptions(props.reasons).empty(copy::QH_EMPTY())
                        .variant(Prop::bind(move || match props.variant.get() { QualityHoldVariant::Rows => ListVariant::Rows, QualityHoldVariant::Index => ListVariant::Index }))
                        .on_select(move |i: &u32| at.set(*i))
                )
                .child(
                    hold_button().label(copy::QH_RELEASE()).variant(HoldButtonVariant::Confirm).disabled(Prop::bind(move || at.get() == u32::MAX)).on_confirm(move || cx.emit(QualityHoldEvent::Release(at.get_untracked())))
                )
        })
    })
}
