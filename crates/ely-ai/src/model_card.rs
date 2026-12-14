//! 2585 ModelCard: one model: its name and version, what it is for, its strengths on a radar, its limits and prices, and a key to try it. (compose 56501100)

use ely_nsh_base::{ButtonVariant, DescriptionListVariant, HeadingVariant, RadarChartVariant, StackVariant, TextVariant, button, description_list, heading, radar_chart, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ModelCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ModelCardProps {
    /// The model.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its version.
    #[prop(default)]
    pub version: Prop<SharedString>,
    /// What it is for.
    #[prop(default)]
    pub about: Prop<SharedString>,
    /// Reasoning, coding, vision, speed and cost, 0 to 10.
    #[prop(default)]
    pub scores: Prop<Vec<f64>>,
    /// Context, output, input price, output price, cutoff.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// Filled or outline.
    #[prop(default)]
    pub variant: Prop<ModelCardVariant>,
}

/// The looks of [`ModelCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ModelCardVariant {
    /// Filled.
    #[default]
    Filled,
    /// Outline.
    Outline,
}

/// What a [`ModelCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ModelCardEvent {
    /// Try was pressed.
    Try,
}

/// one model: its name and version, what it is for, its strengths on a radar, its limits and prices, and a key to try it.
#[component]
pub fn ModelCard(props: ModelCardProps, cx: Scope<ModelCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).index(props.version).variant(HeadingVariant::Title)
                )
                .child(
                    text().text(props.about).variant(TextVariant::Body)
                )
                .child(
                    radar_chart().label(copy::MK_STRENGTHS()).axes(split(copy::MK_AXES())).series(Prop::bind(move || vec![props.name.get()])).values(Prop::bind(move || vec![props.scores.get()]))
                        .variant(Prop::bind(move || match props.variant.get() { ModelCardVariant::Filled => RadarChartVariant::Filled, ModelCardVariant::Outline => RadarChartVariant::Outline }))
                )
                .child(
                    description_list().title(copy::MK_SPECS()).terms(split(copy::MK_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                )
                .child(
                    button().label(copy::MK_TRY()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ModelCardEvent::Try))
                )
        })
    })
}
