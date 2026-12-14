//! 0766 DriverRoster: the drivers on today's roster as faces with their status, and each one's shift, vehicle and hours left in a table that opens them. (compose ad5a89da)

use ely_nsh_base::{DataTableVariant, PresenceAvatarsVariant, Size, StackVariant, data_table, presence_avatars, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DriverRoster`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DriverRosterProps {
    /// The drivers.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each driver's status: 0 on duty, 1 on a break, 2 driving, 3 off.
    #[prop(default)]
    pub statuses: Prop<Vec<u32>>,
    /// Each driver: name, shift, vehicle, hours left.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Stacked faces or a roster.
    #[prop(default)]
    pub variant: Prop<DriverRosterVariant>,
}

/// The looks of [`DriverRoster`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DriverRosterVariant {
    /// Stacked faces.
    #[default]
    Stack,
    /// A roster.
    Roster,
}

/// What a [`DriverRoster`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DriverRosterEvent {
    /// A driver was opened.
    #[args(driver)]
    Open(u32),
}

/// the drivers on today's roster as faces with their status, and each one's shift, vehicle and hours left in a table that opens them.
#[component]
pub fn DriverRoster(props: DriverRosterProps, cx: Scope<DriverRosterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    presence_avatars().label(copy::DR_ON_SHIFT()).names(props.names).statuses(props.statuses).labels(split(copy::DR_WORDS())).max(6)
                        .variant(Prop::bind(move || match props.variant.get() { DriverRosterVariant::Stack => PresenceAvatarsVariant::Stack, DriverRosterVariant::Roster => PresenceAvatarsVariant::Roster }))
                        .on_select(move |i: &u32| cx.emit(DriverRosterEvent::Open(*i)))
                )
                .child(
                    data_table().label(copy::DR_TABLE()).columns(split(copy::DR_COLUMNS())).rows(props.rows).empty(copy::DR_EMPTY()).variant(DataTableVariant::Outline).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(DriverRosterEvent::Open(*i)))
                )
        })
    })
}
