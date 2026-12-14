//! 2399 PipelineMap: a pipeline end to end: each segment laid out at its length, and each station with its pressure. (compose df1b3680)

use ely_nsh_base::{DescriptionListVariant, ModuleRackVariant, StackVariant, description_list, module_rack, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PipelineMap`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PipelineMapProps {
    /// Each segment, upstream first.
    #[prop(default)]
    pub segments: Prop<Vec<SharedString>>,
    /// Each segment's length, in km.
    #[prop(default)]
    pub lengths: Prop<Vec<u32>>,
    /// Each station.
    #[prop(default)]
    pub stations: Prop<Vec<SharedString>>,
    /// Each station's pressure.
    #[prop(default)]
    pub pressures: Prop<Vec<SharedString>>,
    /// Bone or ink.
    #[prop(default)]
    pub variant: Prop<PipelineMapVariant>,
}

/// The looks of [`PipelineMap`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PipelineMapVariant {
    /// Bone.
    #[default]
    Bone,
    /// Ink.
    Ink,
}

/// a pipeline end to end: each segment laid out at its length, and each station with its pressure.
#[component]
pub fn PipelineMap(props: PipelineMapProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    module_rack().label(copy::PM_TITLE()).modules(props.segments).values(props.lengths).total(Prop::bind(move || props.lengths.with(|l| l.iter().sum::<u32>()))).labels(split(copy::PM_WORDS()))
                        .variant(Prop::bind(move || match props.variant.get() { PipelineMapVariant::Bone => ModuleRackVariant::Bone, PipelineMapVariant::Ink => ModuleRackVariant::Ink }))
                )
                .child(
                    description_list().title(copy::PM_STATIONS()).terms(props.stations).details(props.pressures).variant(DescriptionListVariant::Rows)
                )
        })
    })
}
