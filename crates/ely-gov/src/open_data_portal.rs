//! 2523 OpenDataPortal: the open data portal: the portal's headline figures, and a search across datasets by category with each dataset's format and update. (compose 5fb7f096)

use ely_nsh_base::{KpiStripVariant, SpotlightEvent, SpotlightVariant, StackVariant, kpi_strip, spotlight, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OpenDataPortal`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OpenDataPortalProps {
    /// Datasets, downloads this month and last update.
    #[prop(default)]
    pub figures: Prop<Vec<SharedString>>,
    /// The categories.
    #[prop(default)]
    pub categories: Prop<Vec<SharedString>>,
    /// Each category's datasets.
    #[prop(default)]
    pub datasets: Prop<Vec<Vec<SharedString>>>,
    /// Each dataset's format and update, shaped like `datasets`.
    #[prop(default)]
    pub details: Prop<Vec<Vec<SharedString>>>,
    /// With a preview or a list.
    #[prop(default)]
    pub variant: Prop<OpenDataPortalVariant>,
}

/// The looks of [`OpenDataPortal`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OpenDataPortalVariant {
    /// With a preview.
    #[default]
    Preview,
    /// A list.
    List,
}

/// What a [`OpenDataPortal`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OpenDataPortalEvent {
    /// A dataset was opened.
    #[args(category, dataset)]
    Open(u32, u32),
}

/// the open data portal: the portal's headline figures, and a search across datasets by category with each dataset's format and update.
#[component]
pub fn OpenDataPortal(props: OpenDataPortalProps, cx: Scope<OpenDataPortalEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::OP_FIGURES()).items(split(copy::OP_TERMS())).values(props.figures).variant(KpiStripVariant::Strip)
                )
                .child(
                    spotlight().label(copy::OP_SEARCH()).placeholder(copy::OP_HINT()).categories(props.categories).results(props.datasets).details(props.details).hint(copy::OP_KEYS()).empty(copy::OP_NONE())
                        .variant(Prop::bind(move || match props.variant.get() { OpenDataPortalVariant::Preview => SpotlightVariant::Preview, OpenDataPortalVariant::List => SpotlightVariant::List }))
                        .on_open(move |e: &SpotlightEvent| if let SpotlightEvent::Open(c, d) = e { cx.emit(OpenDataPortalEvent::Open(*c, *d)) })
                )
        })
    })
}
