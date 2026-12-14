//! 2312 RelayEvents: protection relay events: a count of trips, and the event log to filter by level and follow. (compose df1b3680)

use ely_nsh_base::{BadgeVariant, HeadingVariant, LogViewerVariant, StackVariant, badge, heading, log_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RelayEvents`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RelayEventsProps {
    /// Each event, `LEVEL: message`, oldest first.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// A console or bare.
    #[prop(default)]
    pub variant: Prop<RelayEventsVariant>,
}

/// The looks of [`RelayEvents`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RelayEventsVariant {
    /// A console.
    #[default]
    Console,
    /// Bare.
    Bare,
}

/// protection relay events: a count of trips, and the event log to filter by level and follow.
#[component]
pub fn RelayEvents(props: RelayEventsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let trips = move || { let level = split(copy::RE_LEVELS()).get(1).cloned().unwrap_or_default(); props.lines.with(|l| l.iter().filter(|x| x.starts_with(&format!("{level}:"))).count()) };
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(copy::RE_TITLE()).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(copy::RE_TRIPS().replace("{n}", &trips().to_string())))).variant(BadgeVariant::Accent)
                        )
                )
                .child(
                    log_viewer().label(copy::RE_LOG()).lines(props.lines).placeholder(copy::RE_FILTER()).levels(split(copy::RE_LEVELS())).follow(copy::RE_FOLLOW()).paused(copy::RE_PAUSED())
                        .variant(Prop::bind(move || match props.variant.get() { RelayEventsVariant::Console => LogViewerVariant::Console, RelayEventsVariant::Bare => LogViewerVariant::Bare }))
                )
        })
    })
}
