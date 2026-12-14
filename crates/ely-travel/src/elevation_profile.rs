//! 1820 ElevationProfile: the ups and downs of a route: the height along it as a trace, and the climb, descent and highest point in cells beside it. (compose f117ead0)

use ely_nsh_base::{DescriptionListVariant, LineChartVariant, StackVariant, description_list, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ElevationProfile`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ElevationProfileProps {
    /// The height at each mark, in metres.
    #[prop(default)]
    pub heights: Prop<Vec<f64>>,
    /// The distance marks.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// Climb, descent and highest point, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// An area or a line.
    #[prop(default)]
    pub variant: Prop<ElevationProfileVariant>,
}

/// The looks of [`ElevationProfile`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ElevationProfileVariant {
    /// An area.
    #[default]
    Area,
    /// A line.
    Line,
}

/// the ups and downs of a route: the height along it as a trace, and the climb, descent and highest point in cells beside it.
#[component]
pub fn ElevationProfile(props: ElevationProfileProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    line_chart().label(copy::EL_LABEL()).series(split(copy::EL_SERIES())).values(Prop::bind(move || vec![props.heights.get()])).ticks(props.ticks).unit(copy::EL_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { ElevationProfileVariant::Area => LineChartVariant::Area, ElevationProfileVariant::Line => LineChartVariant::Line }))
                )
                .child(
                    description_list().title(copy::EL_STATS()).terms(split(copy::EL_TERMS())).details(props.figures).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
