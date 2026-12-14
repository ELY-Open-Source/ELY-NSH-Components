//! 2357 DayAheadBids: day-ahead bids: the time left to gate closure, the volume and price bid for each hour in a table to edit, and a key to submit. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, CountdownVariant, EditableTableEvent, EditableTableVariant, Size, StackVariant, button, countdown, editable_table, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DayAheadBids`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DayAheadBidsProps {
    /// Gate closure, in milliseconds since the Unix epoch.
    #[prop(default)]
    pub closes: Prop<f64>,
    /// The delivery hours.
    #[prop(default)]
    pub hours: Prop<Vec<SharedString>>,
    /// Each hour's volume and price.
    #[prop(default)]
    pub bids: Prop<Vec<Vec<SharedString>>>,
    /// A grid or a sheet.
    #[prop(default)]
    pub variant: Prop<DayAheadBidsVariant>,
}

/// The looks of [`DayAheadBids`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DayAheadBidsVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`DayAheadBids`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DayAheadBidsEvent {
    /// A bid was edited.
    #[args(hour, field, value)]
    Bid(u32, u32, String),
    /// Submit was pressed.
    Submit,
}

/// day-ahead bids: the time left to gate closure, the volume and price bid for each hour in a table to edit, and a key to submit.
#[component]
pub fn DayAheadBids(props: DayAheadBidsProps, cx: Scope<DayAheadBidsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.hours.with(|h| h.iter().enumerate().map(|(i, x)| { let mut r = vec![x.clone()]; r.extend(props.bids.with(|b| b.get(i).cloned().unwrap_or_default())); r }).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    countdown().label(copy::DA_CLOSES()).target(props.closes).units(split(copy::DA_UNITS())).done(copy::DA_CLOSED()).variant(CountdownVariant::Segments).size(Size::Small)
                )
                .child(
                    editable_table().label(copy::DA_TITLE()).columns(split(copy::DA_COLUMNS())).rows(Prop::bind(rows)).edit(copy::DA_EDIT()).invalid(copy::DA_INVALID())
                        .variant(Prop::bind(move || match props.variant.get() { DayAheadBidsVariant::Grid => EditableTableVariant::Grid, DayAheadBidsVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; cx.emit(DayAheadBidsEvent::Bid(*r, c.saturating_sub(1), v.clone())) })
                )
                .child(
                    button().label(copy::DA_SUBMIT()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DayAheadBidsEvent::Submit))
                )
        })
    })
}
