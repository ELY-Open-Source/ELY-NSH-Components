//! 2390 CommunitySolar: a community solar share: the project, the share of it subscribed, credits this year, and a key to manage the subscription. (compose df1b3680)

use ely_nsh_base::{CardVariant, DescriptionListVariant, ProgressRingVariant, card, description_list, progress_ring};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CommunitySolar`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CommunitySolarProps {
    /// The project.
    #[prop(default)]
    pub project: Prop<SharedString>,
    /// Where it is.
    #[prop(default)]
    pub location: Prop<SharedString>,
    /// The share subscribed, in percent.
    #[prop(default)]
    pub share: Prop<f64>,
    /// Capacity, credits this year and the discount.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// An outline or a rail.
    #[prop(default)]
    pub variant: Prop<CommunitySolarVariant>,
}

/// The looks of [`CommunitySolar`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommunitySolarVariant {
    /// An outline.
    #[default]
    Outline,
    /// A rail.
    Rail,
}

/// What a [`CommunitySolar`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommunitySolarEvent {
    /// Manage was pressed.
    Manage,
}

/// a community solar share: the project, the share of it subscribed, credits this year, and a key to manage the subscription.
#[component]
pub fn CommunitySolar(props: CommunitySolarProps, cx: Scope<CommunitySolarEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            card().title(props.project).body(props.location).meta(copy::CS_META()).action(copy::CS_MANAGE())
                .variant(Prop::bind(move || match props.variant.get() { CommunitySolarVariant::Outline => CardVariant::Outline, CommunitySolarVariant::Rail => CardVariant::Rail }))
                .on_action(move || cx.emit(CommunitySolarEvent::Manage))
                .child(
                    progress_ring().label(copy::CS_SHARE()).value(props.share).format(copy::CS_FORMAT()).variant(ProgressRingVariant::Segments)
                )
                .child(
                    description_list().terms(split(copy::CS_TERMS())).details(props.figures).variant(DescriptionListVariant::Cells)
                )
        })
    })
}
