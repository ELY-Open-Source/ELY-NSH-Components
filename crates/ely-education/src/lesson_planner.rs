//! 0991 LessonPlanner: planning one lesson: its title and date, the objective, the steps in order with room to add and reorder them, the materials as tags, and a key that saves the plan. (compose 0ca0a536)

use ely_nsh_base::{ButtonVariant, DatePickerVariant, DynamicFieldListVariant, HeadingVariant, Size, StackVariant, TagInputVariant, TextAreaVariant, button, date_picker, dynamic_field_list, heading, stack, tag_input, text_area};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LessonPlanner`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LessonPlannerProps {
    /// The lesson.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The lesson date, `2026-12-14`.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// What students will be able to do.
    #[prop(default)]
    pub objective: Prop<SharedString>,
    /// The steps.
    #[prop(default)]
    pub steps: Prop<Vec<SharedString>>,
    /// What is needed.
    #[prop(default)]
    pub materials: Prop<Vec<SharedString>>,
    /// Slots or rows of steps.
    #[prop(default)]
    pub variant: Prop<LessonPlannerVariant>,
}

/// The looks of [`LessonPlanner`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LessonPlannerVariant {
    /// Slots.
    #[default]
    Slots,
    /// Rows.
    Rows,
}

/// What a [`LessonPlanner`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LessonPlannerEvent {
    /// The plan was saved.
    #[args(date, objective, steps)]
    Save(String, String, Vec<String>),
}

/// planning one lesson: its title and date, the objective, the steps in order with room to add and reorder them, the materials as tags, and a key that saves the plan.
#[component]
pub fn LessonPlanner(props: LessonPlannerProps, cx: Scope<LessonPlannerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let date = signal(String::new());
            let goal = signal(String::new());
            let steps = signal(Vec::<String>::new());
            effect(move || date.set(props.date.get().to_string()));
            effect(move || goal.set(props.objective.get().to_string()));
            effect(move || steps.set(props.steps.with(|s| s.iter().map(|x| x.to_string()).collect())));
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.title).index(copy::LN_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    date_picker().label(copy::LN_DATE()).value(props.date).keys(split(copy::LN_DATE_KEYS())).weekdays(split(copy::LN_WEEKDAYS())).months(split(copy::LN_MONTHS())).variant(DatePickerVariant::Single).size(Size::Small)
                        .on_change(move |v: &String| date.set(v.clone()))
                )
                .child(
                    text_area().label(copy::LN_OBJECTIVE()).value(props.objective).placeholder(copy::LN_OBJECTIVE_HINT()).max(300).variant(TextAreaVariant::Fixed).on_change(move |v: &String| goal.set(v.clone()))
                )
                .child(
                    dynamic_field_list().title(copy::LN_STEPS()).item_label(copy::LN_STEP()).items(props.steps).max(10).add(copy::LN_ADD()).limit(copy::LN_LIMIT()).actions(split(copy::LN_STEP_KEYS()))
                        .variant(Prop::bind(move || match props.variant.get() { LessonPlannerVariant::Slots => DynamicFieldListVariant::Slots, LessonPlannerVariant::Rows => DynamicFieldListVariant::Rows }))
                        .on_change(move |v: &Vec<String>| steps.set(v.clone()))
                )
                .child(
                    tag_input().label(copy::LN_MATERIALS()).tags(props.materials).add(copy::LN_ADD_TAG()).placeholder(copy::LN_TAG_HINT()).remove(copy::LN_REMOVE()).variant(TagInputVariant::Outline).size(Size::Small)
                )
                .child(
                    button().label(copy::LN_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(LessonPlannerEvent::Save(date.get(), goal.get(), steps.get())))
                )
        })
    })
}
