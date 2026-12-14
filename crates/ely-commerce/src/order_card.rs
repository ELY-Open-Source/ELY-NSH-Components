//! 0647 OrderCard: one order as a card: number, date and total, its products as a row of thumbnails, the status on a badge and a split key for track, return or buy again. (compose bb3b4726)

use ely_nsh_base::{BadgeVariant, CardVariant, Size, SplitButtonVariant, StackVariant, badge, card, split_button, stack, thumbnail};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OrderCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OrderCardProps {
    /// The order number.
    #[prop(default)]
    pub order: Prop<SharedString>,
    /// When it was placed.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// What it came to.
    #[prop(default)]
    pub total: Prop<SharedString>,
    /// Its status.
    #[prop(default)]
    pub status: Prop<SharedString>,
    /// Its products' photos.
    #[prop(default)]
    pub photos: Prop<Vec<SharedString>>,
    /// An outlined or railed card.
    #[prop(default)]
    pub variant: Prop<OrderCardVariant>,
}

/// The looks of [`OrderCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OrderCardVariant {
    /// An outlined card.
    #[default]
    Outline,
    /// A railed card.
    Rail,
}

/// What a [`OrderCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OrderCardEvent {
    /// Track (0), return (1) or buy again (2) was asked for.
    #[args(action)]
    Action(u32),
}

/// one order as a card: number, date and total, its products as a row of thumbnails, the status on a badge and a split key for track, return or buy again.
#[component]
pub fn OrderCard(props: OrderCardProps, cx: Scope<OrderCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let thumbs = dynamic(move || stack().variant(StackVariant::Row).children(props.photos.get().into_iter().enumerate().map(|(i, src)|
                thumbnail().src(src).label(SharedString::from(copy::OC_ITEM().replace("{n}", &(i + 1).to_string()))).size(Size::Small))).into_element());
            card().title(props.order).meta(Prop::bind(move || SharedString::from(copy::OC_META().replace("{date}", &props.date.get()).replace("{total}", &props.total.get()))))
                .variant(Prop::bind(move || match props.variant.get() { OrderCardVariant::Outline => CardVariant::Outline, OrderCardVariant::Rail => CardVariant::Rail }))
                .child(
                    badge().label(props.status).variant(BadgeVariant::Outline)
                )
                .child(
                    thumbs
                )
                .child(
                    split_button().label(copy::OC_TRACK()).items(split(copy::OC_MORE_ITEMS())).more(copy::OC_MORE()).variant(SplitButtonVariant::Outline).size(Size::Small)
                        .on_press(move || cx.emit(OrderCardEvent::Action(0))).on_select(move |i: &u32| cx.emit(OrderCardEvent::Action(i + 1)))
                )
        })
    })
}
