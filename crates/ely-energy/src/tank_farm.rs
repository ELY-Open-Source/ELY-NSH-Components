//! 2405 TankFarm: the tank farm: each tank's fill in a ring with its product beneath. (compose df1b3680)

use ely_nsh_base::{HeadingVariant, ProgressRingVariant, StackVariant, TextVariant, heading, progress_ring, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TankFarm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TankFarmProps {
    /// Each tank.
    #[prop(default)]
    pub tanks: Prop<Vec<SharedString>>,
    /// Each tank's product.
    #[prop(default)]
    pub products: Prop<Vec<SharedString>>,
    /// Each tank's fill, in percent.
    #[prop(default)]
    pub fill: Prop<Vec<f64>>,
    /// Ticks or segments.
    #[prop(default)]
    pub variant: Prop<TankFarmVariant>,
}

/// The looks of [`TankFarm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TankFarmVariant {
    /// Ticks.
    #[default]
    Ticks,
    /// Segments.
    Segments,
}

/// the tank farm: each tank's fill in a ring with its product beneath.
#[component]
pub fn TankFarm(props: TankFarmProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rings = dynamic(move || stack().variant(StackVariant::Grid).columns(3).children(props.tanks.get().into_iter().enumerate().map(move |(i, t)|
              stack().variant(StackVariant::Column)
                .child(progress_ring().label(t).value(props.fill.with(|f| f.get(i).copied().unwrap_or(0.0))).format(copy::TF_FORMAT())
                  .variant(match props.variant.get() { TankFarmVariant::Ticks => ProgressRingVariant::Ticks, TankFarmVariant::Segments => ProgressRingVariant::Segments }))
                .child(text().text(props.products.with(|p| p.get(i).cloned().unwrap_or_default())).variant(TextVariant::Muted)).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::TF_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rings
                )
        })
    })
}
