//! 1588 AutomationLog: what the automations did, line by line, filtered by level, following the newest. (compose 7fde77d6)

use ely_nsh_base::{HeadingVariant, LogViewerVariant, StackVariant, heading, log_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AutomationLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AutomationLogProps {
    /// The lines, oldest first, each LEVEL: message.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// A console or bare log.
    #[prop(default)]
    pub variant: Prop<AutomationLogVariant>,
}

/// The looks of [`AutomationLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AutomationLogVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// what the automations did, line by line, filtered by level, following the newest.
#[component]
pub fn AutomationLog(props: AutomationLogProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AG_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    log_viewer().label(copy::AG_TITLE()).lines(props.lines).placeholder(copy::AG_FILTER()).levels(split(copy::AG_LEVELS())).follow(copy::AG_FOLLOW()).paused(copy::AG_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { AutomationLogVariant::Console => LogViewerVariant::Console, AutomationLogVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
