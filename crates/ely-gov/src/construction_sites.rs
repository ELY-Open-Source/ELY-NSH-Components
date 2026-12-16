//! 2449 ConstructionSites: the city's building sites: their schedules on a chart with today marked, and the open site notices. (compose 5fb7f096)

use ely_nsh_base::{GanttChartVariant, Size, StackVariant, gantt_chart, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ConstructionSites`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ConstructionSitesProps {
    /// The sites.
    #[prop(default)]
    pub sites: Prop<Vec<SharedString>>,
    /// Each site's first day.
    #[prop(default)]
    pub starts: Prop<Vec<u32>>,
    /// Each site's length in days.
    #[prop(default)]
    pub durations: Prop<Vec<u32>>,
    /// Today's day.
    #[prop(default)]
    pub today: Prop<u32>,
    /// Open notices on dust, noise or safety.
    #[prop(default)]
    pub notices: Prop<Vec<SharedString>>,
    /// The site each notice is for.
    #[prop(default)]
    pub places: Prop<Vec<SharedString>>,
    /// Bars or a ruled chart.
    #[prop(default)]
    pub variant: Prop<ConstructionSitesVariant>,
}

/// The looks of [`ConstructionSites`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ConstructionSitesVariant {
    /// Bars.
    #[default]
    Bars,
    /// A ruled chart.
    Ruled,
}

/// What a [`ConstructionSites`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ConstructionSitesEvent {
    /// A site was chosen.
    #[args(site)]
    Select(u32),
    /// A notice was opened.
    #[args(notice)]
    Notice(u32),
}

/// the city's building sites: their schedules on a chart with today marked, and the open site notices.
#[component]
pub fn ConstructionSites(props: ConstructionSitesProps, cx: Scope<ConstructionSitesEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    gantt_chart().label(copy::CS_PLAN()).tasks(props.sites).starts(props.starts).durations(props.durations).today(props.today).marks(split(copy::CS_MARKS())).bar(copy::CS_BAR())
                        .variant(Prop::bind(move || match props.variant.get() { ConstructionSitesVariant::Bars => GanttChartVariant::Bars, ConstructionSitesVariant::Ruled => GanttChartVariant::Ruled }))
                        .on_select(move |i: &u32| cx.emit(ConstructionSitesEvent::Select(*i)))
                )
                .child(
                    list().label(copy::CS_NOTICES()).items(props.notices).descriptions(props.places).empty(copy::CS_CLEAR()).size(Size::Small)
                        .on_select(move |i: &u32| cx.emit(ConstructionSitesEvent::Notice(*i)))
                )
        })
    })
}
