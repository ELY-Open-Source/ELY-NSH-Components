//! 1535 WidgetComplication: a small home widget for a watch face or home screen: a title, one reading on a segment display, and a status dot. (compose 7fde77d6)

use ely_nsh_base::{PanelVariant, SegmentDisplayVariant, Size, StackVariant, StatusDotVariant, panel, segment_display, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WidgetComplication`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WidgetComplicationProps {
    /// What it shows.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The reading, as shown.
    #[prop(default)]
    pub value: Prop<SharedString>,
    /// The reading's unit.
    #[prop(default)]
    pub unit: Prop<SharedString>,
    /// A ruled or ink panel.
    #[prop(default)]
    pub variant: Prop<WidgetComplicationVariant>,
}

/// The looks of [`WidgetComplication`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WidgetComplicationVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An ink panel.
    Ink,
}

/// a small home widget for a watch face or home screen: a title, one reading on a segment display, and a status dot.
#[component]
pub fn WidgetComplication(props: WidgetComplicationProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            panel().title(props.title).meta(copy::WC_META())
                .variant(Prop::bind(move || match props.variant.get() { WidgetComplicationVariant::Ruled => PanelVariant::Ruled, WidgetComplicationVariant::Ink => PanelVariant::Ink }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            segment_display().label(props.title).value(props.value).unit(props.unit).places(4).variant(SegmentDisplayVariant::Led).size(Size::Small)
                        )
                        .child(
                            status_dot().label(copy::WC_LIVE()).variant(StatusDotVariant::Online).size(Size::Small)
                        )
                )
        })
    })
}
