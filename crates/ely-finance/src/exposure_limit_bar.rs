//! 0439 ExposureLimitBar: each limit as a cell bar filling toward its cap, the lamp lighting where usage crosses the warning line. (compose b5d59089)

use ely_nsh_base::{LedIndicatorVariant, PanelVariant, ProgressBarVariant, Size, StackVariant, led_indicator, panel, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ExposureLimitBar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ExposureLimitBarProps {
    /// Limit names.
    #[prop(default)]
    pub limits: Prop<Vec<SharedString>>,
    /// Usage per limit, 0 to 1.
    #[prop(default)]
    pub usage: Prop<Vec<f64>>,
    /// The share from which a lamp lights.
    #[prop(default)]
    pub warning: Prop<f64>,
    /// Cells or scan bars.
    #[prop(default)]
    pub variant: Prop<ExposureLimitBarVariant>,
    /// The bars' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`ExposureLimitBar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ExposureLimitBarVariant {
    /// Cell bars.
    #[default]
    Cells,
    /// Scanning bars.
    Scan,
}

/// each limit as a cell bar filling toward its cap, the lamp lighting where usage crosses the warning line.
#[component]
pub fn ExposureLimitBar(props: ExposureLimitBarProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { ExposureLimitBarVariant::Cells => ProgressBarVariant::Cells, ExposureLimitBarVariant::Scan => ProgressBarVariant::Scan };
            let rows = dynamic(move || props.limits.get().into_iter().enumerate().map(move |(i, name)| {
                let used = move || props.usage.with(|u| u.get(i).copied().unwrap_or_default());
                stack().variant(StackVariant::Row).size(props.size)
                    .child(led_indicator().label(name.clone()).lit(Prop::bind(move || used() >= props.warning.get())).on(copy::EL_WARNING()).off(copy::EL_OK()).variant(LedIndicatorVariant::Signal).size(props.size))
                    .child(progress_bar().label(name).value(Prop::bind(used)).format(copy::EL_FORMAT()).variant(Prop::bind(look)).size(props.size))
            }).collect::<Vec<_>>());
            panel().title(copy::EL_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Column).size(props.size)
                        .child(rows)
                )
        })
    })
}
