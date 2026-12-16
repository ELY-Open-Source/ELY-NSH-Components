//! 0972 QuestionMultiSelect: a question with several right answers: the question with a select-all-that-apply note, the choices to tick, a key that checks them, and how many were right. (compose 06b0671c)

use ely_nsh_base::{BadgeVariant, ButtonVariant, CheckboxGroupVariant, HeadingVariant, StackVariant, TextVariant, badge, button, checkbox_group, heading, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuestionMultiSelect`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuestionMultiSelectProps {
    /// Where it sits, `Question 4 of 10`.
    #[prop(default)]
    pub progress: Prop<SharedString>,
    /// The question.
    #[prop(default)]
    pub question: Prop<SharedString>,
    /// The choices.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The right choices.
    #[prop(default)]
    pub answers: Prop<Vec<u32>>,
    /// List or cards.
    #[prop(default)]
    pub variant: Prop<QuestionMultiSelectVariant>,
}

/// The looks of [`QuestionMultiSelect`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuestionMultiSelectVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`QuestionMultiSelect`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuestionMultiSelectEvent {
    /// The ticked choices were checked.
    #[args(choices)]
    Answer(Vec<u32>),
}

/// a question with several right answers: the question with a select-all-that-apply note, the choices to tick, a key that checks them, and how many were right.
#[component]
pub fn QuestionMultiSelect(props: QuestionMultiSelectProps, cx: Scope<QuestionMultiSelectEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let ticked = signal(Vec::<String>::new());
            let checked = signal(false);
            let chosen = move || props.options.with(|o| ticked.with(|t| (0..o.len() as u32).filter(|i| t.iter().any(|s| s.as_str() == o[*i as usize].as_ref())).collect::<Vec<_>>()));
            let score = move || { let c = chosen(); let a = props.answers.get(); let hit = c.iter().filter(|i| a.contains(i)).count(); let miss = c.len() - hit + a.iter().filter(|i| !c.contains(i)).count();
                SharedString::from(copy::MS_SCORE().replace("{hit}", &hit.to_string()).replace("{total}", &a.len().to_string()).replace("{miss}", &miss.to_string())) };
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.question).index(props.progress).variant(HeadingVariant::Section)
                )
                .child(
                    text().text(copy::MS_ALL()).variant(TextVariant::Muted)
                )
                .child(
                    checkbox_group().label(props.question).items(props.options).disabled(Prop::bind(move || checked.get()))
                        .variant(Prop::bind(move || match props.variant.get() { QuestionMultiSelectVariant::List => CheckboxGroupVariant::List, QuestionMultiSelectVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| ticked.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::MS_CHECK()).variant(ButtonVariant::Primary).disabled(Prop::bind(move || ticked.with(|t| t.is_empty()) || checked.get()))
                                .on_press(move || { checked.set(true); cx.emit(QuestionMultiSelectEvent::Answer(chosen())) })
                        )
                        .child(
                            badge().label(Prop::bind(move || if checked.get() { score() } else { SharedString::default() })).announce(Prop::bind(score)).variant(BadgeVariant::Outline)
                        )
                )
        })
    })
}
