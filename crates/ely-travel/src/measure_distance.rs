//! 1819 MeasureDistance: measuring on the map: the points dropped in order, the distance and area they make, and keys to undo the last or clear. (compose f117ead0)

use ely_nsh_base::{ButtonGroupVariant, FrameVariant, KpiStripVariant, ListVariant, Size, StackVariant, button_group, frame, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MeasureDistance`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MeasureDistanceProps {
    /// The points dropped, in order.
    #[prop(default)]
    pub points: Prop<Vec<SharedString>>,
    /// Distance and area, as shown.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// Ruler or bracket frame.
    #[prop(default)]
    pub variant: Prop<MeasureDistanceVariant>,
}

/// The looks of [`MeasureDistance`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MeasureDistanceVariant {
    /// A ruler frame.
    #[default]
    Ruler,
    /// A bracket frame.
    Bracket,
}

/// What a [`MeasureDistance`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MeasureDistanceEvent {
    /// 0 undo, 1 clear.
    #[args(key)]
    Key(u32),
}

/// measuring on the map: the points dropped in order, the distance and area they make, and keys to undo the last or clear.
#[component]
pub fn MeasureDistance(props: MeasureDistanceProps, cx: Scope<MeasureDistanceEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::MD_TAG())
                .variant(Prop::bind(move || match props.variant.get() { MeasureDistanceVariant::Ruler => FrameVariant::Ruler, MeasureDistanceVariant::Bracket => FrameVariant::Bracket }))
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            kpi_strip().label(copy::MD_FIGURES()).items(split(copy::MD_ITEMS())).values(props.figures).variant(KpiStripVariant::Strip)
                        )
                        .child(
                            list().label(copy::MD_POINTS()).items(props.points).empty(copy::MD_EMPTY()).variant(ListVariant::Index).size(Size::Small)
                        )
                        .child(
                            button_group().label(copy::MD_ACTIONS()).items(split(copy::MD_KEYS())).variant(ButtonGroupVariant::Outline).on_press(move |i: &u32| cx.emit(MeasureDistanceEvent::Key(*i)))
                        )
                )
        })
    })
}
