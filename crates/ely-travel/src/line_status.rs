//! 1750 LineStatus: how each line is running: a lamp and state word per line in a grid, when it was checked, and a link to the full report. (compose cd2e5442)

use ely_nsh_base::{LinkVariant, PanelVariant, StackVariant, StatusDotVariant, TextVariant, link, panel, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LineStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LineStatusProps {
    /// The lines.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Each line's state: 0 good, 1 minor delays, 2 severe delays, 3 closed.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// When it was checked, as shown.
    #[prop(default)]
    pub updated: Prop<SharedString>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<LineStatusVariant>,
}

/// The looks of [`LineStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LineStatusVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// What a [`LineStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LineStatusEvent {
    /// The report link was pressed.
    Report,
}

/// how each line is running: a lamp and state word per line in a grid, when it was checked, and a link to the full report.
#[component]
pub fn LineStatus(props: LineStatusProps, cx: Scope<LineStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || {
              let states = props.states.get();
              stack().variant(StackVariant::Grid).columns(2).children(props.lines.get().into_iter().enumerate().map(|(i, l)| {
                let s = states.get(i).copied().unwrap_or(0).min(3);
                let look = [StatusDotVariant::Online, StatusDotVariant::Idle, StatusDotVariant::Busy, StatusDotVariant::Offline][s as usize];
                stack().variant(StackVariant::Row).child(text().text(l).variant(TextVariant::Body)).child(status_dot().label(ely_nsh_base::copy::parts(copy::LS_STATES()).into_iter().nth(s as usize).unwrap_or_default()).variant(look)).into_element()
              }).collect::<Vec<_>>())
            });
            panel().title(copy::LS_TITLE()).meta(props.updated)
                .variant(Prop::bind(move || match props.variant.get() { LineStatusVariant::Ruled => PanelVariant::Ruled, LineStatusVariant::Inset => PanelVariant::Inset }))
                .child(
                    rows
                )
                .child(
                    link().text(copy::LS_REPORT()).variant(LinkVariant::External).on_press(move || cx.emit(LineStatusEvent::Report))
                )
        })
    })
}
