//! 0727 PickList: the lines of a pick as ticks, each with its bin and count, how many are picked as a bar, and finished once all are ticked. (compose ad5a89da)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, ProgressBarVariant, StackVariant, button, checkbox_group, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PickList`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PickListProps {
    /// What to pick.
    #[prop(default)]
    pub skus: Prop<Vec<SharedString>>,
    /// Where each lies.
    #[prop(default)]
    pub bins: Prop<Vec<SharedString>>,
    /// How many of each.
    #[prop(default)]
    pub counts: Prop<Vec<SharedString>>,
    /// Rows or cards.
    #[prop(default)]
    pub variant: Prop<PickListVariant>,
}

/// The looks of [`PickList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PickListVariant {
    /// Rows.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`PickList`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PickListEvent {
    /// How many lines are ticked.
    #[args(picked)]
    Change(u32),
    /// Every line was picked.
    Done,
}

/// the lines of a pick as ticks, each with its bin and count, how many are picked as a bar, and finished once all are ticked.
#[component]
pub fn PickList(props: PickListProps, cx: Scope<PickListEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picked = signal(Vec::<SharedString>::new());
            let total = move || props.skus.with(|s| s.len());
            stack().variant(StackVariant::Column)
                .child(
                    progress_bar().label(copy::PL_PROGRESS()).value(Prop::bind(move || picked.with(|p| p.len()) as f64 / total().max(1) as f64 * 100.0)).format(copy::PL_FORMAT()).variant(ProgressBarVariant::Cells)
                )
                .child(
                    checkbox_group().label(copy::PL_LINES()).items(props.skus).hints(props.bins).meta(props.counts).value(Prop::bind(move || picked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { PickListVariant::List => CheckboxGroupVariant::List, PickListVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| { picked.set(v.iter().map(|s| SharedString::from(s.clone())).collect()); cx.emit(PickListEvent::Change(v.len() as u32)) })
                )
                .child(
                    button().label(copy::PL_DONE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picked.with(|p| p.len()) < total())).on_press(move || cx.emit(PickListEvent::Done))
                )
        })
    })
}
