//! 2215 ChecklistInspection: a round's inspection checklist: the asset, each check with what to look for, a remark, and a key to file it. (compose 247baaca)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, HeadingVariant, StackVariant, button, checkbox_group, heading, stack, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ChecklistInspection`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ChecklistInspectionProps {
    /// The asset inspected.
    #[prop(default)]
    pub asset: Prop<SharedString>,
    /// Each check.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// What to look for in each.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// A list or cards.
    #[prop(default)]
    pub variant: Prop<ChecklistInspectionVariant>,
}

/// The looks of [`ChecklistInspection`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ChecklistInspectionVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`ChecklistInspection`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ChecklistInspectionEvent {
    /// The checklist was filed.
    #[args(passed, remark)]
    File(Vec<String>, String),
}

/// a round's inspection checklist: the asset, each check with what to look for, a remark, and a key to file it.
#[component]
pub fn ChecklistInspection(props: ChecklistInspectionProps, cx: Scope<ChecklistInspectionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let passed = signal(Vec::<String>::new());
            let remark = signal(String::new());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.asset).variant(HeadingVariant::Section)
                        .index(Prop::bind(move || SharedString::from(copy::CI_DONE().replace("{n}", &passed.with(|p| p.len()).to_string()).replace("{total}", &props.items.with(|i| i.len()).to_string()))))
                )
                .child(
                    checkbox_group().label(copy::CI_CHECKS()).items(props.items).hints(props.hints).value(Prop::bind(move || passed.get().into_iter().map(SharedString::from).collect::<Vec<_>>()))
                        .variant(Prop::bind(move || match props.variant.get() { ChecklistInspectionVariant::List => CheckboxGroupVariant::List, ChecklistInspectionVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| passed.set(v.clone()))
                )
                .child(
                    text_area().label(copy::CI_REMARK()).placeholder(copy::CI_REMARK_HINT()).value(Prop::bind(move || SharedString::from(remark.get()))).on_change(move |v: &String| remark.set(v.clone()))
                )
                .child(
                    button().label(copy::CI_FILE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(ChecklistInspectionEvent::File(passed.get_untracked(), remark.get_untracked())))
                )
        })
    })
}
