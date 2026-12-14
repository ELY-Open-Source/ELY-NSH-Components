//! 1252 TerraformPlanDiff: a Terraform plan before apply: counts to add, change and destroy, a warning when anything is destroyed, the changed resources, the chosen one's diff, and a key held to apply. (compose 849b3d11)

use ely_nsh_base::{CalloutVariant, DiffViewerVariant, HoldButtonVariant, KpiStripVariant, ListVariant, Size, StackVariant, callout, diff_viewer, hold_button, kpi_strip, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TerraformPlanDiff`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TerraformPlanDiffProps {
    /// The changed resources, each led by + to add, ~ to change or - to destroy.
    #[prop(default)]
    pub resources: Prop<Vec<SharedString>>,
    /// Each resource's lines before.
    #[prop(default)]
    pub before: Prop<Vec<Vec<SharedString>>>,
    /// Each resource's lines after.
    #[prop(default)]
    pub after: Prop<Vec<Vec<SharedString>>>,
    /// Split or unified diff.
    #[prop(default)]
    pub variant: Prop<TerraformPlanDiffVariant>,
}

/// The looks of [`TerraformPlanDiff`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TerraformPlanDiffVariant {
    /// Side by side.
    #[default]
    Split,
    /// Unified.
    Unified,
}

/// What a [`TerraformPlanDiff`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TerraformPlanDiffEvent {
    /// The plan was applied.
    Apply,
}

/// a Terraform plan before apply: counts to add, change and destroy, a warning when anything is destroyed, the changed resources, the chosen one's diff, and a key held to apply.
#[component]
pub fn TerraformPlanDiff(props: TerraformPlanDiffProps, cx: Scope<TerraformPlanDiffEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let at = signal(0usize);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let count = move |mark: char| props.resources.with(|r| r.iter().filter(|x| x.starts_with(mark)).count());
            let word = |s: SharedString, b: bool| ely_nsh_base::copy::part(s, b as usize);
            let side = move |v: &Vec<Vec<SharedString>>| v.get(at.get()).cloned().unwrap_or_default();
            stack().variant(StackVariant::Column)
                .child(
                    kpi_strip().label(copy::TF_STATS()).items(split(copy::TF_STAT_NAMES())).variant(KpiStripVariant::Ink)
                        .values(Prop::bind(move || ['+', '~', '-'].into_iter().map(|m| SharedString::from(count(m).to_string())).collect::<Vec<_>>()))
                )
                .child(
                    callout().title(Prop::bind(move || word(copy::TF_VERDICTS(), count('-') > 0))).body(Prop::bind(move || word(copy::TF_VERDICT_BODIES(), count('-') > 0)))
                        .variant(Prop::bind(move || if count('-') > 0 { CalloutVariant::Warning } else { CalloutVariant::Note }))
                )
                .child(
                    list().label(copy::TF_RESOURCES()).items(props.resources).empty(copy::TF_NONE()).variant(ListVariant::Rows).size(Size::Small).on_select(move |i: &u32| at.set(*i as usize))
                )
                .child(
                    diff_viewer().label(copy::TF_DIFF()).titles(split(copy::TF_SIDES())).counts(split(copy::TF_COUNTS())).modes(split(copy::TF_MODES()))
                        .before(Prop::bind(move || props.before.with(side))).after(Prop::bind(move || props.after.with(side)))
                        .variant(Prop::bind(move || match props.variant.get() { TerraformPlanDiffVariant::Split => DiffViewerVariant::Split, TerraformPlanDiffVariant::Unified => DiffViewerVariant::Unified }))
                )
                .child(
                    hold_button().label(copy::TF_APPLY()).variant(Prop::bind(move || if count('-') > 0 { HoldButtonVariant::Erase } else { HoldButtonVariant::Confirm })).size(Size::Small).on_confirm(move || cx.emit(TerraformPlanDiffEvent::Apply))
                )
        })
    })
}
