//! 1489 ViewerCount: who is watching: the count with its change and trend, and the latest people to join. (compose dd463052)

use ely_nsh_base::{Size, StackVariant, StatCardVariant, avatar_group, stack, stat_card};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ViewerCount`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ViewerCountProps {
    /// The viewers now, as shown.
    #[prop(default)]
    pub count: Prop<SharedString>,
    /// The change against an hour ago, signed.
    #[prop(default)]
    pub change: Prop<SharedString>,
    /// The count over the stream.
    #[prop(default)]
    pub trend: Prop<Vec<f32>>,
    /// The latest people to join.
    #[prop(default)]
    pub joined: Prop<Vec<SharedString>>,
    /// Plate or ink card.
    #[prop(default)]
    pub variant: Prop<ViewerCountVariant>,
}

/// The looks of [`ViewerCount`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ViewerCountVariant {
    /// A plate.
    #[default]
    Plate,
    /// Ink.
    Ink,
}

/// who is watching: the count with its change and trend, and the latest people to join.
#[component]
pub fn ViewerCount(props: ViewerCountProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    stat_card().label(copy::VW_LABEL()).value(props.count).delta(props.change).up(copy::VW_UP()).down(copy::VW_DOWN()).period(copy::VW_PERIOD()).trend(props.trend)
                        .variant(Prop::bind(move || match props.variant.get() { ViewerCountVariant::Plate => StatCardVariant::Plate, ViewerCountVariant::Ink => StatCardVariant::Ink }))
                )
                .child(
                    avatar_group().names(props.joined).label(copy::VW_JOINED()).max(4).overflow(copy::VW_OVERFLOW()).more(copy::VW_MORE()).size(Size::Small)
                )
        })
    })
}
