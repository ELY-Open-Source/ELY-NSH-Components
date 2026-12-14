//! 1015 DegreeAudit: how close a student is to graduating: the share of credits done on a ring, each requirement with its credits done against needed as a bar, and the courses still to take. (compose 0ca0a536)

use ely_nsh_base::{HeadingVariant, ListVariant, ProgressBarVariant, ProgressRingVariant, Size, StackVariant, heading, list, progress_bar, progress_ring, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DegreeAudit`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DegreeAuditProps {
    /// The degree.
    #[prop(default)]
    pub programme: Prop<SharedString>,
    /// The requirement groups.
    #[prop(default)]
    pub requirements: Prop<Vec<SharedString>>,
    /// Credits done in each.
    #[prop(default)]
    pub done: Prop<Vec<f64>>,
    /// Credits needed in each.
    #[prop(default)]
    pub needed: Prop<Vec<f64>>,
    /// The courses still to take.
    #[prop(default)]
    pub remaining: Prop<Vec<SharedString>>,
    /// Fill or cell bars.
    #[prop(default)]
    pub variant: Prop<DegreeAuditVariant>,
}

/// The looks of [`DegreeAudit`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DegreeAuditVariant {
    /// Filled bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// What a [`DegreeAudit`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DegreeAuditEvent {
    /// A remaining course was chosen.
    #[args(course)]
    Select(u32),
}

/// how close a student is to graduating: the share of credits done on a ring, each requirement with its credits done against needed as a bar, and the courses still to take.
#[component]
pub fn DegreeAudit(props: DegreeAuditProps, cx: Scope<DegreeAuditEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let share = move || { let n: f64 = props.needed.with(|n| n.iter().sum()); if n > 0.0 { props.done.with(|d| d.iter().zip(props.needed.get()).map(|(a, b)| a.min(b)).sum::<f64>()) / n * 100.0 } else { 0.0 } };
            let bars = dynamic(move || {
                let look = match props.variant.get() { DegreeAuditVariant::Fill => ProgressBarVariant::Fill, DegreeAuditVariant::Cells => ProgressBarVariant::Cells };
                let done = props.done.get();
                let needed = props.needed.get();
                stack().variant(StackVariant::Column)
                    .children(props.requirements.get().into_iter().enumerate().map(move |(i, r)| { let (d, n) = (done.get(i).copied().unwrap_or(0.0), needed.get(i).copied().unwrap_or(0.0));
                        progress_bar().label(r).value(if n > 0.0 { (d / n * 100.0).min(100.0) } else { 100.0 }).format(SharedString::from(copy::DA_FORMAT().replace("{done}", &format!("{d:.0}")).replace("{needed}", &format!("{n:.0}")))).variant(look).size(Size::Small) }))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            progress_ring().label(copy::DA_RING()).value(Prop::bind(share)).format(copy::DA_RING_FORMAT()).variant(ProgressRingVariant::Ticks)
                        )
                        .child(
                            heading().text(props.programme).variant(HeadingVariant::Section)
                        )
                )
                .child(
                    bars
                )
                .child(
                    list().label(copy::DA_REMAINING()).items(props.remaining).empty(copy::DA_NONE()).variant(ListVariant::Index).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(DegreeAuditEvent::Select(*i)))
                )
        })
    })
}
