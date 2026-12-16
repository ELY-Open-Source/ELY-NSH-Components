//! 0994 AssignmentCreator: setting new homework: the title, the instructions in a rich editor, the due date, the points, how it is handed in, whether late work is taken, and keys to assign it now or save a draft. (compose 06b0671c)

use ely_nsh_base::{DatePickerVariant, NumberFieldVariant, NumberRange, RadioGroupVariant, RichTextEditorVariant, SelectItem, Size, SplitButtonVariant, StackVariant, date_picker, multi_select, number_field, radio_group, rich_text_editor, split_button, stack, switch, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssignmentCreator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssignmentCreatorProps {
    /// The classes it can be set for.
    #[prop(default)]
    pub classes: Prop<Vec<SharedString>>,
    /// Docked or floating editor toolbar.
    #[prop(default)]
    pub variant: Prop<AssignmentCreatorVariant>,
}

/// The looks of [`AssignmentCreator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssignmentCreatorVariant {
    /// A docked toolbar.
    #[default]
    Docked,
    /// A floating toolbar.
    Floating,
}

/// What a [`AssignmentCreator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssignmentCreatorEvent {
    /// The assignment was set.
    #[args(title, due, points)]
    Assign(String, String, f64),
    /// A draft was saved.
    Draft,
}

/// setting new homework: the title, the instructions in a rich editor, the due date, the points, how it is handed in, whether late work is taken, and keys to assign it now or save a draft.
#[component]
pub fn AssignmentCreator(props: AssignmentCreatorProps, cx: Scope<AssignmentCreatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let title = signal(String::new());
            let due = signal(String::new());
            let points = signal(10.0f64);
            stack().variant(StackVariant::Column)
                .child(
                    text_field().label(copy::AN_TITLE()).placeholder(copy::AN_TITLE_HINT()).on_change(move |v: &String| title.set(v.clone()))
                )
                .child(
                    multi_select().label(copy::AN_CLASSES()).items(Prop::bind(move || props.classes.get().into_iter().map(|c| SelectItem::new(c.to_string(), c)).collect::<Vec<_>>())).placeholder(copy::AN_CLASSES_HINT()).remove(copy::AN_REMOVE()).clear(copy::AN_CLEAR()).size(Size::Small)
                )
                .child(
                    rich_text_editor().label(copy::AN_INSTRUCTIONS()).placeholder(copy::AN_INSTRUCTIONS_HINT()).tools(split(copy::AN_TOOLS())).names(split(copy::AN_TOOL_NAMES())).count(copy::AN_COUNT())
                        .variant(Prop::bind(move || match props.variant.get() { AssignmentCreatorVariant::Docked => RichTextEditorVariant::Docked, AssignmentCreatorVariant::Floating => RichTextEditorVariant::Floating }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            date_picker().label(copy::AN_DUE()).keys(split(copy::AN_DATE_KEYS())).weekdays(split(copy::AN_WEEKDAYS())).months(split(copy::AN_MONTHS())).variant(DatePickerVariant::Single).size(Size::Small).on_change(move |v: &String| due.set(v.clone()))
                        )
                        .child(
                            number_field().label(copy::AN_POINTS()).value(Prop::bind(move || points.get())).range(NumberRange::new(0.0, 100.0, 1.0)).variant(NumberFieldVariant::Spin).size(Size::Small).on_change(move |v: &f64| points.set(*v))
                        )
                )
                .child(
                    radio_group().label(copy::AN_HANDIN()).items(split(copy::AN_HANDIN_KINDS())).value(0).variant(RadioGroupVariant::List).size(Size::Small)
                )
                .child(
                    switch().label(copy::AN_LATE()).hint(copy::AN_LATE_HINT()).on(copy::AN_ON()).off(copy::AN_OFF()).size(Size::Small)
                )
                .child(
                    split_button().label(copy::AN_ASSIGN()).items(split(copy::AN_MORE_KEYS())).more(copy::AN_MORE()).variant(SplitButtonVariant::Primary).disabled(Prop::bind(move || title.with(|t| t.trim().is_empty()) || due.with(|d| d.is_empty())))
                        .on_press(move || cx.emit(AssignmentCreatorEvent::Assign(title.get(), due.get(), points.get())))
                        .on_select(move |_: &u32| cx.emit(AssignmentCreatorEvent::Draft))
                )
        })
    })
}
