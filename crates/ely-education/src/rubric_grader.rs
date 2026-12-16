//! 0983 RubricGrader: marking against a rubric: each criterion with its levels to pick from, the total marks so far against the maximum, a comment, and a key that saves the grade once every criterion has a level. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, HeadingVariant, InlineEditVariant, NumberDisplayVariant, Size, StackVariant, button, heading, inline_edit, number_display, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RubricGrader`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RubricGraderProps {
    /// Whose work is being marked.
    #[prop(default)]
    pub student: Prop<SharedString>,
    /// What it is marked on.
    #[prop(default)]
    pub criteria: Prop<Vec<SharedString>>,
    /// The levels, lowest first; each is worth its index plus one.
    #[prop(default)]
    pub levels: Prop<Vec<SharedString>>,
    /// A plain total or one with its change.
    #[prop(default)]
    pub variant: Prop<RubricGraderVariant>,
}

/// The looks of [`RubricGrader`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RubricGraderVariant {
    /// A plain total.
    #[default]
    Plain,
    /// A total with its change.
    Delta,
}

/// What a [`RubricGrader`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RubricGraderEvent {
    /// The grade was saved.
    #[args(levels, comment)]
    Save(Vec<u32>, String),
}

/// marking against a rubric: each criterion with its levels to pick from, the total marks so far against the maximum, a comment, and a key that saves the grade once every criterion has a level.
#[component]
pub fn RubricGrader(props: RubricGraderProps, cx: Scope<RubricGraderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let picks = signal(Vec::<Option<u32>>::new());
            let note = signal(String::new());
            effect(move || picks.set(vec![None; props.criteria.with(|c| c.len())]));
            let total = move || picks.with(|p| p.iter().flatten().map(|x| x + 1).sum::<u32>() as f64);
            let rows = dynamic(move || {
                let levels = props.levels.get();
                stack().variant(StackVariant::Column)
                    .children(props.criteria.get().into_iter().enumerate().map(move |(i, c)| segmented_control().label(c).items(levels.clone()).value(picks.with(|p| p.get(i).copied().flatten().unwrap_or(u32::MAX))).size(Size::Small)
                        .on_change(move |v: &u32| picks.update(|p| { if let Some(x) = p.get_mut(i) { *x = Some(*v) } }))))
                    .into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.student).index(copy::RG_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    rows
                )
                .child(
                    number_display().label(Prop::bind(move || SharedString::from(copy::RG_TOTAL().replace("{max}", &(props.criteria.with(|c| c.len()) * props.levels.with(|l| l.len())).to_string())))).value(Prop::bind(total)).decimals(0).unit(copy::RG_UNIT())
                        .variant(Prop::bind(move || match props.variant.get() { RubricGraderVariant::Plain => NumberDisplayVariant::Plain, RubricGraderVariant::Delta => NumberDisplayVariant::Delta }))
                )
                .child(
                    inline_edit().label(copy::RG_COMMENT()).placeholder(copy::RG_HINT()).variant(InlineEditVariant::Body).on_commit(move |v: &String| note.set(v.clone()))
                )
                .child(
                    button().label(copy::RG_SAVE()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || picks.with(|p| p.iter().any(|x| x.is_none()))))
                        .on_press(move || cx.emit(RubricGraderEvent::Save(picks.with(|p| p.iter().map(|x| x.unwrap_or(0)).collect()), note.get())))
                )
        })
    })
}
