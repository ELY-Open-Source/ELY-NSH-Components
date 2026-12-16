//! 1748 TransitRouteCard: one way to get there by transit: the leave and arrive times, the lines to ride as tags in order, the walk, the fare, and a key to take it. (compose cd2e5442)

use ely_nsh_base::{CaptionVariant, CardVariant, Size, StackVariant, TagVariant, caption, card, stack, tag};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TransitRouteCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TransitRouteCardProps {
    /// Leave and arrive, as shown.
    #[prop(default)]
    pub times: Prop<SharedString>,
    /// How long it takes, as shown.
    #[prop(default)]
    pub duration: Prop<SharedString>,
    /// The lines to ride, in order.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The walking in total, as shown.
    #[prop(default)]
    pub walk: Prop<SharedString>,
    /// The fare, as shown.
    #[prop(default)]
    pub fare: Prop<SharedString>,
    /// Outline or ink card.
    #[prop(default)]
    pub variant: Prop<TransitRouteCardVariant>,
}

/// The looks of [`TransitRouteCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransitRouteCardVariant {
    /// An outline card.
    #[default]
    Outline,
    /// An ink card.
    Ink,
}

/// What a [`TransitRouteCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransitRouteCardEvent {
    /// Go was pressed.
    Go,
}

/// one way to get there by transit: the leave and arrive times, the lines to ride as tags in order, the walk, the fare, and a key to take it.
#[component]
pub fn TransitRouteCard(props: TransitRouteCardProps, cx: Scope<TransitRouteCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let legs = dynamic(move || stack().variant(StackVariant::Row).children(props.lines.get().into_iter().map(|l| tag().label(l).variant(TagVariant::Ink).size(Size::Small).into_element()).collect::<Vec<_>>()));
            card().title(props.times).body(props.duration).meta(props.fare).action(copy::TR_GO())
                .variant(Prop::bind(move || match props.variant.get() { TransitRouteCardVariant::Outline => CardVariant::Outline, TransitRouteCardVariant::Ink => CardVariant::Ink }))
                .on_action(move || cx.emit(TransitRouteCardEvent::Go))
                .child(
                    legs
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::TR_WALK().replace("{walk}", &props.walk.get())))).variant(CaptionVariant::Figure)
                )
        })
    })
}
