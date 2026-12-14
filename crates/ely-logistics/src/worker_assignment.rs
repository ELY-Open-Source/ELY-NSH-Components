//! 0734 WorkerAssignment: who works where on this shift: the zones on a strip, the crew ticked into the chosen zone, and how many each zone has as bars. (compose ad5a89da)

use ely_nsh_base::{BarChartVariant, CheckboxGroupVariant, StackVariant, bar_chart, checkbox_group, segmented_nav, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WorkerAssignment`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WorkerAssignmentProps {
    /// The zones.
    #[prop(default)]
    pub zones: Prop<Vec<SharedString>>,
    /// The people on shift.
    #[prop(default)]
    pub crew: Prop<Vec<SharedString>>,
    /// Each person's zone, from 1; 0 for none.
    #[prop(default)]
    pub assigned: Prop<Vec<u32>>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<WorkerAssignmentVariant>,
}

/// The looks of [`WorkerAssignment`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WorkerAssignmentVariant {
    /// Rows.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`WorkerAssignment`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WorkerAssignmentEvent {
    /// A person was moved; zone 0 is none.
    #[args(person, zone)]
    Assign(u32, u32),
}

/// who works where on this shift: the zones on a strip, the crew ticked into the chosen zone, and how many each zone has as bars.
#[component]
pub fn WorkerAssignment(props: WorkerAssignmentProps, cx: Scope<WorkerAssignmentEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let zone = signal(0u32);
            let at = signal(Vec::<u32>::new());
            effect(move || at.set(props.assigned.get()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let here = move || { let z = zone.get() + 1; props.crew.with(|c| at.with(|a| c.iter().enumerate().filter(|(i, _)| a.get(*i).copied() == Some(z)).map(|(_, n)| n.clone()).collect::<Vec<_>>())) };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_nav().label(copy::WA_ZONES()).items(props.zones).current(Prop::bind(move || zone.get())).on_change(move |i: &u32| zone.set(*i))
                )
                .child(
                    checkbox_group().label(copy::WA_CREW()).items(props.crew).value(Prop::bind(here))
                        .variant(Prop::bind(move || match props.variant.get() { WorkerAssignmentVariant::List => CheckboxGroupVariant::List, WorkerAssignmentVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { let z = zone.get() + 1; let crew = props.crew.get();
                        at.update(|a| { a.resize(crew.len(), 0); for (i, n) in crew.iter().enumerate() { let on = v.iter().any(|x| x.as_str() == n.as_ref()); if on && a[i] != z { a[i] = z; cx.emit(WorkerAssignmentEvent::Assign(i as u32, z)) } else if !on && a[i] == z { a[i] = 0; cx.emit(WorkerAssignmentEvent::Assign(i as u32, 0)) } } }) })
                )
                .child(
                    bar_chart().label(copy::WA_COVER()).series(split(copy::WA_SERIES())).categories(props.zones).unit(copy::WA_UNIT()).variant(BarChartVariant::Grouped)
                        .values(Prop::bind(move || vec![(1..=props.zones.with(|z| z.len()) as u32).map(|z| at.with(|a| a.iter().filter(|&&x| x == z).count()) as f64).collect::<Vec<_>>()]))
                )
        })
    })
}
