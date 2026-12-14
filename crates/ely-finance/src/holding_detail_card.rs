//! 0404 HoldingDetailCard: one holding: its value and return on a stat card, the position's terms listed and close or add one press away. (compose b5d59089)

use ely_nsh_base::{ButtonVariant, CardVariant, DescriptionListVariant, StackVariant, button, card, description_list, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`HoldingDetailCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct HoldingDetailCardProps {
    /// The instrument.
    #[prop(default)]
    pub symbol: Prop<SharedString>,
    /// Market value.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// Total return, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// Value since bought.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// Quantity, average cost, last, weight and first bought.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<HoldingDetailCardVariant>,
}

/// The looks of [`HoldingDetailCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum HoldingDetailCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// An inverted card.
    Ink,
}

/// What a [`HoldingDetailCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum HoldingDetailCardEvent {
    /// Closing was asked for.
    Close,
    /// Adding was asked for.
    Add,
}

/// one holding: its value and return on a stat card, the position's terms listed and close or add one press away.
#[component]
pub fn HoldingDetailCard(props: HoldingDetailCardProps, cx: Scope<HoldingDetailCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.symbol).meta(copy::HD_TITLE())
                .variant(Prop::bind(move || match props.variant.get() { HoldingDetailCardVariant::Outline => CardVariant::Outline, HoldingDetailCardVariant::Ink => CardVariant::Ink }))
                .child(
                    stat_card().label(copy::HD_VALUE()).value(props.value).delta(props.change).up(copy::HD_UP()).down(copy::HD_DOWN()).period(copy::HD_PERIOD()).trend(props.trend)
                )
                .child(
                    description_list().title(copy::HD_TERMS()).terms(split(copy::HD_TERM_NAMES())).details(props.terms).variant(DescriptionListVariant::Rows)
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::HD_ADD()).variant(ButtonVariant::Outline).on_press(move || cx.emit(HoldingDetailCardEvent::Add))
                        )
                        .child(
                            button().label(copy::HD_CLOSE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(HoldingDetailCardEvent::Close))
                        )
                )
        })
    })
}
