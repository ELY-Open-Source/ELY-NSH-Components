//! 1573 EcoScore: the home's eco score as a lit ring, with tips to raise it. (compose 7fde77d6)

use ely_nsh_base::{LedRingVariant, ListVariant, Size, StackVariant, led_ring, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EcoScore`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EcoScoreProps {
    /// The score, 0 to 1.
    #[prop(default)]
    pub score: Prop<f32>,
    /// The tips, most useful first.
    #[prop(default)]
    pub tips: Prop<Vec<SharedString>>,
    /// A signal or ink ring.
    #[prop(default)]
    pub variant: Prop<EcoScoreVariant>,
}

/// The looks of [`EcoScore`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EcoScoreVariant {
    /// A signal ring.
    #[default]
    Signal,
    /// An ink ring.
    Ink,
}

/// What a [`EcoScore`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EcoScoreEvent {
    /// A tip was opened.
    #[args(index)]
    Tip(u32),
}

/// the home's eco score as a lit ring, with tips to raise it.
#[component]
pub fn EcoScore(props: EcoScoreProps, cx: Scope<EcoScoreEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    led_ring().label(copy::EO_LABEL()).modes(split(copy::EO_MODES())).value(props.score).mode(1).readout(copy::EO_READOUT()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { EcoScoreVariant::Signal => LedRingVariant::Signal, EcoScoreVariant::Ink => LedRingVariant::Ink }))
                )
                .child(
                    list().label(copy::EO_TIPS()).items(props.tips).empty(copy::EO_EMPTY()).variant(ListVariant::Index).size(Size::Small).on_select(move |i: &u32| cx.emit(EcoScoreEvent::Tip(*i)))
                )
        })
    })
}
