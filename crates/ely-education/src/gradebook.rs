//! 0990 Gradebook: every mark for a class: students down, assignments across, each mark editable in place, and each student's average and the class average worked out as marks change. (compose 06b0671c)

use ely_nsh_base::{EditableTableEvent, EditableTableVariant, StackVariant, TextVariant, editable_table, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`Gradebook`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct GradebookProps {
    /// The assignments.
    #[prop(default)]
    pub assignments: Prop<Vec<SharedString>>,
    /// The students.
    #[prop(default)]
    pub students: Prop<Vec<SharedString>>,
    /// Each student's marks, one per assignment.
    #[prop(default)]
    pub marks: Prop<Vec<Vec<SharedString>>>,
    /// Grid or sheet.
    #[prop(default)]
    pub variant: Prop<GradebookVariant>,
}

/// The looks of [`Gradebook`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum GradebookVariant {
    /// A grid.
    #[default]
    Grid,
    /// A sheet.
    Sheet,
}

/// What a [`Gradebook`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum GradebookEvent {
    /// A mark was changed.
    #[args(student, assignment, mark)]
    Mark(u32, u32, String),
}

/// every mark for a class: students down, assignments across, each mark editable in place, and each student's average and the class average worked out as marks change.
#[component]
pub fn Gradebook(props: GradebookProps, cx: Scope<GradebookEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = signal(Vec::<Vec<SharedString>>::new());
            effect(move || marks.set(props.marks.get()));
            let mean = |r: &[SharedString]| { let v: Vec<f64> = r.iter().filter_map(|x| x.parse().ok()).collect(); if v.is_empty() { String::from("–") } else { format!("{:.1}", v.iter().sum::<f64>() / v.len() as f64) } };
            let rows = move || props.students.with(|s| marks.with(|m| s.iter().enumerate().map(|(i, n)| { let r = m.get(i).cloned().unwrap_or_default(); let mut row = vec![n.clone()]; row.extend(r.iter().cloned()); row.push(mean(&r).into()); row }).collect::<Vec<_>>()));
            let class_mean = move || SharedString::from(copy::GB_CLASS().replace("{mean}", &marks.with(|m| mean(&m.iter().flatten().cloned().collect::<Vec<_>>()))));
            stack().variant(StackVariant::Column)
                .child(
                    editable_table().label(copy::GB_LABEL()).edit(copy::GB_EDIT()).invalid(copy::GB_INVALID())
                        .columns(Prop::bind(move || { let mut c = vec![SharedString::from(copy::GB_STUDENT())]; c.extend(props.assignments.get()); c.push(copy::GB_AVERAGE().into()); c }))
                        .rows(Prop::bind(rows))
                        .variant(Prop::bind(move || match props.variant.get() { GradebookVariant::Grid => EditableTableVariant::Grid, GradebookVariant::Sheet => EditableTableVariant::Sheet }))
                        .on_change(move |e: &EditableTableEvent| { let EditableTableEvent::Change(r, c, v) = e; if *c >= 1 && (*c as usize) <= props.assignments.with(|a| a.len()) {
                        marks.update(|m| { if let Some(x) = m.get_mut(*r as usize).and_then(|row| row.get_mut(*c as usize - 1)) { *x = v.clone().into() } });
                        cx.emit(GradebookEvent::Mark(*r, *c - 1, v.clone())) } })
                )
                .child(
                    text().text(Prop::bind(class_mean)).variant(TextVariant::Muted)
                )
        })
    })
}
