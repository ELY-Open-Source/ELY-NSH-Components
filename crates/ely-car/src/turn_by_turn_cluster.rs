//! 1630 TurnByTurnCluster: the next turn in the cluster: the arrow, the distance in big type, the street, and a bar that empties as the turn nears. (compose eaaaed5c)

use ely_nsh_base::{HeadingVariant, IconGlyph, ProgressBarVariant, Size, StackVariant, heading, icon, progress_bar, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TurnByTurnCluster`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TurnByTurnClusterProps {
    /// The street to turn into.
    #[prop(default)]
    pub street: Prop<SharedString>,
    /// The distance to the turn.
    #[prop(default)]
    pub metres: Prop<f64>,
    /// The distance when this turn was announced.
    #[prop(default)]
    pub from: Prop<f64>,
    /// A fill or scan bar.
    #[prop(default)]
    pub variant: Prop<TurnByTurnClusterVariant>,
}

/// The looks of [`TurnByTurnCluster`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TurnByTurnClusterVariant {
    /// A fill bar.
    #[default]
    Fill,
    /// A scan bar.
    Scan,
}

/// the next turn in the cluster: the arrow, the distance in big type, the street, and a bar that empties as the turn nears.
#[component]
pub fn TurnByTurnCluster(props: TurnByTurnClusterProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::ArrowRight).label(Some(SharedString::from(copy::TB_TURN()))).size(Size::Large)
                        )
                        .child(
                            heading().text(Prop::bind(move || SharedString::from(copy::TB_IN().replace("{m}", &format!("{:.0}", props.metres.get()))))).variant(HeadingVariant::Title)
                        )
                )
                .child(
                    text().text(props.street)
                )
                .child(
                    progress_bar().label(copy::TB_LEFT()).value(Prop::bind(move || (props.metres.get() / props.from.get().max(1.0) * 100.0).min(100.0))).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { TurnByTurnClusterVariant::Fill => ProgressBarVariant::Fill, TurnByTurnClusterVariant::Scan => ProgressBarVariant::Scan }))
                )
        })
    })
}
