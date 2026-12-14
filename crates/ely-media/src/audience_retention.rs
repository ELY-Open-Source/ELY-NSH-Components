//! 2023 AudienceRetention: how long viewers stay: the share still watching across the video as a trace against the channel's usual, with the average view length. (compose 91068e5b)

use ely_nsh_base::{BadgeVariant, HeadingVariant, LineChartVariant, Size, StackVariant, badge, heading, line_chart, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AudienceRetention`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AudienceRetentionProps {
    /// Points along the video.
    #[prop(default)]
    pub ticks: Prop<Vec<SharedString>>,
    /// The share still watching at each point.
    #[prop(default)]
    pub retention: Prop<Vec<f64>>,
    /// The channel's usual share at each point.
    #[prop(default)]
    pub usual: Prop<Vec<f64>>,
    /// The average view length.
    #[prop(default)]
    pub average: Prop<SharedString>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<AudienceRetentionVariant>,
}

/// The looks of [`AudienceRetention`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AudienceRetentionVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`AudienceRetention`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AudienceRetentionEvent {
    /// A point was read.
    #[args(point)]
    Hover(u32),
}

/// how long viewers stay: the share still watching across the video as a trace against the channel's usual, with the average view length.
#[component]
pub fn AudienceRetention(props: AudienceRetentionProps, cx: Scope<AudienceRetentionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::AR_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().variant(BadgeVariant::Outline).size(Size::Small).label(Prop::bind(move || SharedString::from(copy::AR_AVERAGE().replace("{time}", &props.average.get()))))
                        )
                )
                .child(
                    line_chart().label(copy::AR_TITLE()).series(split(copy::AR_SERIES())).ticks(props.ticks).unit(copy::AR_UNIT())
                        .values(Prop::bind(move || vec![props.retention.get(), props.usual.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { AudienceRetentionVariant::Line => LineChartVariant::Line, AudienceRetentionVariant::Area => LineChartVariant::Area }))
                        .on_hover(move |i: &Option<u32>| if let Some(i) = i { cx.emit(AudienceRetentionEvent::Hover(*i)) })
                )
        })
    })
}
