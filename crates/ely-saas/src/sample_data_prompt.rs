//! 1061 SampleDataPrompt: an empty account offered sample data: a plate saying why, the sample sets to choose with what each holds, and keys to load one or start blank. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, EmptyStateVariant, LoadingButtonVariant, RadioGroupVariant, Size, StackVariant, button, empty_state, loading_button, radio_group, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SampleDataPrompt`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SampleDataPromptProps {
    /// The sample sets.
    #[prop(default)]
    pub sets: Prop<Vec<SharedString>>,
    /// What each set holds.
    #[prop(default)]
    pub hints: Prop<Vec<SharedString>>,
    /// Loading: the key spins.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A plate or an inline note.
    #[prop(default)]
    pub variant: Prop<SampleDataPromptVariant>,
}

/// The looks of [`SampleDataPrompt`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SampleDataPromptVariant {
    /// A plate.
    #[default]
    Plate,
    /// An inline note.
    Inline,
}

/// What a [`SampleDataPrompt`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum SampleDataPromptEvent {
    /// A sample set was asked for.
    #[args(set)]
    Load(u32),
    /// Starting blank was asked for.
    Blank,
}

/// an empty account offered sample data: a plate saying why, the sample sets to choose with what each holds, and keys to load one or start blank.
#[component]
pub fn SampleDataPrompt(props: SampleDataPromptProps, cx: Scope<SampleDataPromptEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(0u32);
            stack().variant(StackVariant::Column)
                .child(
                    empty_state().title(copy::SD_TITLE()).body(copy::SD_BODY())
                        .variant(Prop::bind(move || match props.variant.get() { SampleDataPromptVariant::Plate => EmptyStateVariant::Plate, SampleDataPromptVariant::Inline => EmptyStateVariant::Inline }))
                )
                .child(
                    radio_group().label(copy::SD_SETS()).items(props.sets).hints(props.hints).value(Prop::bind(move || pick.get())).variant(RadioGroupVariant::List).size(Size::Small).on_change(move |i: &u32| pick.set(*i))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            loading_button().label(copy::SD_LOAD()).loading(props.loading).variant(LoadingButtonVariant::Primary).on_press(move || cx.emit(SampleDataPromptEvent::Load(pick.get())))
                        )
                        .child(
                            button().label(copy::SD_BLANK()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(SampleDataPromptEvent::Blank))
                        )
                )
        })
    })
}
