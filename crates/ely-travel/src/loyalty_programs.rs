//! 1838 LoyaltyPrograms: the user's travel memberships with their points, how far to the next tier on a bar, and a link to add one. (compose cd2e5442)

use ely_nsh_base::{LinkVariant, ListVariant, ProgressBarVariant, StackVariant, link, list, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LoyaltyPrograms`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LoyaltyProgramsProps {
    /// The memberships.
    #[prop(default)]
    pub programs: Prop<Vec<SharedString>>,
    /// Each one's points and tier, as shown.
    #[prop(default)]
    pub points: Prop<Vec<SharedString>>,
    /// How far to the next tier, 0 to 100.
    #[prop(default)]
    pub tier: Prop<f64>,
    /// A filled or cell bar.
    #[prop(default)]
    pub variant: Prop<LoyaltyProgramsVariant>,
}

/// The looks of [`LoyaltyPrograms`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LoyaltyProgramsVariant {
    /// A filled bar.
    #[default]
    Fill,
    /// A bar of cells.
    Cells,
}

/// What a [`LoyaltyPrograms`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LoyaltyProgramsEvent {
    /// A membership was picked.
    #[args(program)]
    Open(u32),
    /// Add was pressed.
    Add,
}

/// the user's travel memberships with their points, how far to the next tier on a bar, and a link to add one.
#[component]
pub fn LoyaltyPrograms(props: LoyaltyProgramsProps, cx: Scope<LoyaltyProgramsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Column)
                .child(
                    list().label(copy::LY_LABEL()).items(props.programs).descriptions(props.points).empty(copy::LY_EMPTY()).variant(ListVariant::Rows)
                        .on_select(move |i: &u32| cx.emit(LoyaltyProgramsEvent::Open(*i)))
                )
                .child(
                    progress_bar().label(copy::LY_TIER()).value(props.tier).format(copy::LY_TIER_READ())
                        .variant(Prop::bind(move || match props.variant.get() { LoyaltyProgramsVariant::Fill => ProgressBarVariant::Fill, LoyaltyProgramsVariant::Cells => ProgressBarVariant::Cells }))
                )
                .child(
                    link().text(copy::LY_ADD()).variant(LinkVariant::Inline).on_press(move || cx.emit(LoyaltyProgramsEvent::Add))
                )
        })
    })
}
