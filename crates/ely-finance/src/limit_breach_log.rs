//! 0451 LimitBreachLog: limit breaches as a following log, filtered by severity, paused when scrolled back. (compose b5d59089)

use ely_nsh_base::{LogViewerVariant, log_viewer};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LimitBreachLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LimitBreachLogProps {
    /// Log lines, `LEVEL message` each, oldest first.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Console or bare log.
    #[prop(default)]
    pub variant: Prop<LimitBreachLogVariant>,
}

/// The looks of [`LimitBreachLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LimitBreachLogVariant {
    /// A console panel.
    #[default]
    Console,
    /// The lines only.
    Bare,
}

/// limit breaches as a following log, filtered by severity, paused when scrolled back.
#[component]
pub fn LimitBreachLog(props: LimitBreachLogProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            log_viewer().label(copy::LB_TITLE()).lines(props.lines).placeholder(copy::LB_SEARCH()).levels(ely_nsh_base::copy::parts(copy::LB_LEVELS()).into_iter().map(SharedString::from).collect::<Vec<_>>()).follow(copy::LB_FOLLOW()).paused(copy::LB_PAUSED())
                .variant(Prop::bind(move || match props.variant.get() { LimitBreachLogVariant::Console => LogViewerVariant::Console, LimitBreachLogVariant::Bare => LogViewerVariant::Bare }))
        })
    })
}
