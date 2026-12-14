//! 1147 TicketStatusBadge: where a ticket stands at a glance: a lamp and a word for its status, and while it is open, the time left before its response is due. (compose 3f0af7ff)

use ely_nsh_base::{BadgeVariant, CountdownVariant, Size, StackVariant, StatusDotVariant, badge, countdown, stack, status_dot};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TicketStatusBadge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TicketStatusBadgeProps {
    /// The status: 0 new, 1 open, 2 pending, 3 solved, 4 closed.
    #[prop(default)]
    pub status: Prop<u32>,
    /// When a response is due, in milliseconds since the Unix epoch; 0 for none.
    #[prop(default)]
    pub due: Prop<f64>,
    /// A tag or a stamp for the time left.
    #[prop(default)]
    pub variant: Prop<TicketStatusBadgeVariant>,
    /// The badge's size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`TicketStatusBadge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TicketStatusBadgeVariant {
    /// The time left on one line.
    #[default]
    Inline,
    /// The time left in keycaps.
    Segments,
}

/// where a ticket stands at a glance: a lamp and a word for its status, and while it is open, the time left before its response is due.
#[component]
pub fn TicketStatusBadge(props: TicketStatusBadgeProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let due = dynamic(move || if props.status.get() < 3 && props.due.get() > 0.0 {
                countdown().label(copy::TS_DUE()).target(props.due.get()).units(split(copy::TS_UNITS())).done(copy::TS_LATE()).size(Size::Small)
                    .variant(match props.variant.get() { TicketStatusBadgeVariant::Inline => CountdownVariant::Inline, TicketStatusBadgeVariant::Segments => CountdownVariant::Segments }).into_element()
            } else { stack().variant(StackVariant::Row).into_element() });
            stack().variant(StackVariant::Row)
                .child(
                    status_dot().size(props.size).label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::TS_NAMES()).into_iter().nth(props.status.get() as usize).unwrap_or_default())))
                        .variant(Prop::bind(move || match props.status.get() { 0 => StatusDotVariant::Busy, 1 => StatusDotVariant::Online, 2 => StatusDotVariant::Idle, _ => StatusDotVariant::Offline }))
                )
                .child(
                    badge().size(props.size).label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::TS_NAMES()).into_iter().nth(props.status.get() as usize).unwrap_or_default())))
                        .variant(Prop::bind(move || match props.status.get() { 0 => BadgeVariant::Accent, 1 | 2 => BadgeVariant::Ink, _ => BadgeVariant::Outline }))
                )
                .child(
                    due
                )
        })
    })
}
