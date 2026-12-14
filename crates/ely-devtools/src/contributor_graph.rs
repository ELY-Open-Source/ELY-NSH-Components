//! 1175 ContributorGraph: who commits and when: a switch for how many top contributors to show, their weekly commits as traces, and their avatars as a key to the full list. (compose 849b3d11)

use ely_nsh_base::{LineChartVariant, Size, StackVariant, avatar_group, line_chart, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ContributorGraph`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ContributorGraphProps {
    /// The contributors, most commits first.
    #[prop(default)]
    pub people: Prop<Vec<SharedString>>,
    /// The week names.
    #[prop(default)]
    pub weeks: Prop<Vec<SharedString>>,
    /// Each contributor's commits per week.
    #[prop(default)]
    pub commits: Prop<Vec<Vec<f64>>>,
    /// Lines or areas.
    #[prop(default)]
    pub variant: Prop<ContributorGraphVariant>,
}

/// The looks of [`ContributorGraph`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ContributorGraphVariant {
    /// Lines.
    #[default]
    Line,
    /// Areas.
    Area,
}

/// What a [`ContributorGraph`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ContributorGraphEvent {
    /// The full list was asked for.
    People,
}

/// who commits and when: a switch for how many top contributors to show, their weekly commits as traces, and their avatars as a key to the full list.
#[component]
pub fn ContributorGraph(props: ContributorGraphProps, cx: Scope<ContributorGraphEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let top = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let count = move || match top.get() { 0 => 3, 1 => 5, _ => usize::MAX };
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::CO_SHOW()).items(split(copy::CO_TOPS())).value(Prop::bind(move || top.get())).size(Size::Small).on_change(move |i: &u32| top.set(*i))
                )
                .child(
                    line_chart().label(copy::CO_LABEL()).ticks(props.weeks).unit(copy::CO_UNIT())
                        .series(Prop::bind(move || props.people.with(|p| p.iter().take(count()).cloned().collect::<Vec<_>>())))
                        .values(Prop::bind(move || props.commits.with(|c| c.iter().take(count()).cloned().collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { ContributorGraphVariant::Line => LineChartVariant::Line, ContributorGraphVariant::Area => LineChartVariant::Area }))
                )
                .child(
                    avatar_group().names(props.people).label(copy::CO_PEOPLE()).max(5).overflow(copy::CO_MORE()).more(copy::CO_MORE_SAY()).size(Size::Small).on_press(move || cx.emit(ContributorGraphEvent::People))
                )
        })
    })
}
