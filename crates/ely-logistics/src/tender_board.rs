//! 0769 TenderBoard: loads tendered to carriers in a table; the picked tender's time to answer counting down, accepted or declined from a key pair. (compose ad5a89da)

use ely_nsh_base::{CountdownVariant, DataTableVariant, Size, StackVariant, button_group, countdown, data_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TenderBoard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TenderBoardProps {
    /// Each tender: load, lane, rate, pickup.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Each tender's answer-by time, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub deadlines: Prop<Vec<f64>>,
    /// Segment or inline countdown.
    #[prop(default)]
    pub variant: Prop<TenderBoardVariant>,
}

/// The looks of [`TenderBoard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TenderBoardVariant {
    /// Segment digits.
    #[default]
    Segments,
    /// Inline digits.
    Inline,
}

/// What a [`TenderBoard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TenderBoardEvent {
    /// A tender was accepted.
    #[args(tender)]
    Accept(u32),
    /// A tender was declined.
    #[args(tender)]
    Decline(u32),
}

/// loads tendered to carriers in a table; the picked tender's time to answer counting down, accepted or declined from a key pair.
#[component]
pub fn TenderBoard(props: TenderBoardProps, cx: Scope<TenderBoardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::TB_LABEL()).columns(split(copy::TB_COLUMNS())).rows(props.rows).empty(copy::TB_EMPTY()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| pick.set(*i))
                )
                .child(
                    countdown().label(copy::TB_ANSWER()).target(Prop::bind(move || props.deadlines.with(|d| d.get(pick.get() as usize).copied().unwrap_or_default()))).units(split(copy::TB_UNITS())).done(copy::TB_EXPIRED())
                        .variant(Prop::bind(move || match props.variant.get() { TenderBoardVariant::Segments => CountdownVariant::Segments, TenderBoardVariant::Inline => CountdownVariant::Inline }))
                )
                .child(
                    button_group().label(copy::TB_ACTIONS()).items(split(copy::TB_ACTION_NAMES()))
                        .on_press(move |i: &u32| cx.emit(if *i == 0 { TenderBoardEvent::Accept(pick.get()) } else { TenderBoardEvent::Decline(pick.get()) }))
                )
        })
    })
}
