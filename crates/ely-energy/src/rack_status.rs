//! 2341 RackStatus: the battery racks: each rack's state lamp, its charge on a bar, and a key to open it. (compose df1b3680)

use ely_nsh_base::{ButtonVariant, HeadingVariant, ProgressBarVariant, Size, StackVariant, StatusDotVariant, button, heading, progress_bar, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RackStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RackStatusProps {
    /// Each rack.
    #[prop(default)]
    pub racks: Prop<Vec<SharedString>>,
    /// Each rack's state: 0 online, 1 standby, 2 balancing, 3 isolated.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Each rack's charge, in percent.
    #[prop(default)]
    pub charge: Prop<Vec<f64>>,
    /// A fill, cells or a scan.
    #[prop(default)]
    pub variant: Prop<RackStatusVariant>,
}

/// The looks of [`RackStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RackStatusVariant {
    /// A fill.
    #[default]
    Fill,
    /// Cells.
    Cells,
    /// A scan.
    Scan,
}

/// What a [`RackStatus`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RackStatusEvent {
    /// A rack was opened.
    #[args(rack)]
    Open(u32),
}

/// the battery racks: each rack's state lamp, its charge on a bar, and a key to open it.
#[component]
pub fn RackStatus(props: RackStatusProps, cx: Scope<RackStatusEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.racks.get().into_iter().enumerate().map(move |(i, r)| { let s = props.states.with(|v| v.get(i).copied().unwrap_or(0));
              stack().variant(StackVariant::Row)
                .child(status_dot().label(split(copy::RS_STATES()).get(s as usize).cloned().unwrap_or_default()).size(Size::Small)
                  .variant(match s { 0 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, 2 => StatusDotVariant::Busy, _ => StatusDotVariant::Offline }))
                .child(progress_bar().label(r.clone()).value(props.charge.with(|c| c.get(i).copied().unwrap_or(0.0))).format(copy::RS_PERCENT()).size(Size::Small)
                  .variant(match props.variant.get() { RackStatusVariant::Fill => ProgressBarVariant::Fill, RackStatusVariant::Cells => ProgressBarVariant::Cells, RackStatusVariant::Scan => ProgressBarVariant::Scan }))
                .child(button().label(copy::RS_OPEN()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(RackStatusEvent::Open(i as u32)))).into_element() }).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::RS_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
        })
    })
}
