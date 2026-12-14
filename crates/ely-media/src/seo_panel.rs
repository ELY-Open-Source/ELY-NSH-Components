//! 2057 SeoPanel: how a story shows in search: the title and description with their lengths against the limits, the slug, the focus phrase, a preview of the result and a score. (compose 91068e5b)

use ely_nsh_base::{DescriptionListVariant, GaugeChartVariant, Size, StackVariant, TextAreaVariant, description_list, gauge_chart, stack, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SeoPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SeoPanelProps {
    /// The search title.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The search description.
    #[prop(default)]
    pub description: Prop<SharedString>,
    /// The address slug.
    #[prop(default)]
    pub slug: Prop<SharedString>,
    /// The site's address.
    #[prop(default)]
    pub site: Prop<SharedString>,
    /// The search score, 0 to 100.
    #[prop(default)]
    pub score: Prop<f64>,
    /// An arc or a meter.
    #[prop(default)]
    pub variant: Prop<SeoPanelVariant>,
}

/// The looks of [`SeoPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SeoPanelVariant {
    /// An arc.
    #[default]
    Arc,
    /// A meter.
    Meter,
}

/// What a [`SeoPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SeoPanelEvent {
    /// A field changed: 0 title, 1 description, 2 slug, 3 phrase.
    #[args(field, value)]
    Change(u32, String),
}

/// how a story shows in search: the title and description with their lengths against the limits, the slug, the focus phrase, a preview of the result and a score.
#[component]
pub fn SeoPanel(props: SeoPanelProps, cx: Scope<SeoPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let fit = |s: SharedString, max: usize| SharedString::from(copy::SE_LENGTH().replace("{n}", &s.chars().count().to_string()).replace("{max}", &max.to_string()));
            stack().variant(StackVariant::Column)
                .child(
                    gauge_chart().label(copy::SE_SCORE()).value(props.score).max(100.0).unit("").marks(split(copy::SE_MARKS())).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { SeoPanelVariant::Arc => GaugeChartVariant::Arc, SeoPanelVariant::Meter => GaugeChartVariant::Meter }))
                )
                .child(
                    text_field().label(copy::SE_TITLE()).value(props.title).hint(Prop::bind(move || fit(props.title.get(), 60))).size(Size::Small)
                        .on_change(move |v: &String| cx.emit(SeoPanelEvent::Change(0, v.clone())))
                )
                .child(
                    text_area().label(copy::SE_DESCRIPTION()).value(props.description).max(160u32).variant(TextAreaVariant::Fixed)
                        .on_change(move |v: &String| cx.emit(SeoPanelEvent::Change(1, v.clone())))
                )
                .child(
                    text_field().label(copy::SE_SLUG()).value(props.slug).size(Size::Small)
                        .on_change(move |v: &String| cx.emit(SeoPanelEvent::Change(2, v.clone())))
                )
                .child(
                    text_field().label(copy::SE_PHRASE()).placeholder(copy::SE_PHRASE_HINT()).size(Size::Small)
                        .on_change(move |v: &String| cx.emit(SeoPanelEvent::Change(3, v.clone())))
                )
                .child(
                    description_list().title(copy::SE_PREVIEW()).terms(split(copy::SE_PREVIEW_TERMS())).variant(DescriptionListVariant::Rows)
                        .details(Prop::bind(move || vec![props.title.get(), SharedString::from(format!("{}/{}", props.site.get(), props.slug.get())), props.description.get()]))
                )
        })
    })
}
