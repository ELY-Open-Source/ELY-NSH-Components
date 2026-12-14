//! 2238 AndonBoard: the andon board: a scrolling message line, and each station with its call state lit — fine, help, material or stop. (compose 0b56c0d9)

use ely_nsh_base::{CaptionVariant, DotMatrixDisplayVariant, StackVariant, StatusDotVariant, caption, dot_matrix_display, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AndonBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AndonBoardProps {
    /// Each station.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Each station's call: 0 fine, 1 help, 2 material, 3 stop.
    #[prop(default)]
    pub calls: Prop<Vec<u32>>,
    /// The message line.
    #[prop(default)]
    pub messages: Prop<Vec<SharedString>>,
    /// Ink or paper message line.
    #[prop(default)]
    pub variant: Prop<AndonBoardVariant>,
}

/// The looks of [`AndonBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AndonBoardVariant {
    /// An ink line.
    #[default]
    Ink,
    /// A paper line.
    Paper,
}

/// the andon board: a scrolling message line, and each station with its call state lit — fine, help, material or stop.
#[component]
pub fn AndonBoard(props: AndonBoardProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dot_matrix_display().label(copy::AB_TITLE()).messages(props.messages)
                        .variant(Prop::bind(move || match props.variant.get() { AndonBoardVariant::Ink => DotMatrixDisplayVariant::Ink, AndonBoardVariant::Paper => DotMatrixDisplayVariant::Paper }))
                )
                .child(
                    dynamic(move || stack().variant(StackVariant::Grid).columns(4).children(props.stations.get().into_iter().enumerate().map(move |(i, s)| { let c = props.calls.with(|c| c.get(i).copied().unwrap_or(0));
                        stack().variant(StackVariant::Column)
                        .child(status_dot().label(s).variant(match c { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Idle, _ => StatusDotVariant::Busy }))
                        .child(caption().text(split(copy::AB_CALLS()).get(c as usize).cloned().unwrap_or_default()).variant(CaptionVariant::Note)).into_element() }).collect::<Vec<_>>()))
                )
        })
    })
}
