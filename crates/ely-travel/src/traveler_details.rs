//! 1803 TravelerDetails: a traveller's details as on the passport: names, date of birth and passport number, a summary of what to fix, and a key to save. (compose cd2e5442)

use ely_nsh_base::{DatePickerVariant, FormVariant, SpacerVariant, StackVariant, ValidationSummaryVariant, date_picker, form, masked_input, spacer, stack, text_field, validation_summary};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TravelerDetails`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TravelerDetailsProps {
    /// First name, last name and passport number.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// Date of birth, `1990-04-21`.
    #[prop(default)]
    pub birth: Prop<SharedString>,
    /// The last save found errors.
    #[prop(default)]
    pub invalid: Prop<bool>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TravelerDetailsVariant>,
}

/// The looks of [`TravelerDetails`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TravelerDetailsVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`TravelerDetails`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TravelerDetailsEvent {
    /// Save was pressed: first name, last name and passport number.
    #[args(details)]
    Save(Vec<String>),
}

/// a traveller's details as on the passport: names, date of birth and passport number, a summary of what to fix, and a key to save.
#[component]
pub fn TravelerDetails(props: TravelerDetailsProps, cx: Scope<TravelerDetailsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let field = move |i: usize| props.value.with(|v| v.get(i).cloned().unwrap_or_default());
            let typed = signal(props.value.get_untracked().iter().map(|s| s.to_string()).chain(std::iter::repeat(String::new())).take(3).collect::<Vec<String>>());
            effect(move || typed.set(props.value.get().iter().map(|s| s.to_string()).chain(std::iter::repeat(String::new())).take(3).collect::<Vec<String>>()));
            let fix = dynamic(move || if props.invalid.get() { validation_summary().heading(copy::TV_FIX()).items(split(copy::TV_ERRORS())).fields(split(copy::TV_FIELDS())).label(copy::TV_ERRORS_LABEL()).jump(copy::TV_JUMP()).variant(ValidationSummaryVariant::Box).into_element() } else { spacer().variant(SpacerVariant::Blank).into_element() });
            form().title(copy::TV_TITLE()).submit(copy::TV_SAVE()).invalid(props.invalid)
                .variant(Prop::bind(move || match props.variant.get() { TravelerDetailsVariant::Sheet => FormVariant::Sheet, TravelerDetailsVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TravelerDetailsEvent::Save(typed.get_untracked())))
                .child(
                    fix
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::TV_FIRST()).value(Prop::bind(move || field(0))).hint(copy::TV_AS_PASSPORT()).on_change(move |v: &String| typed.update(|t| t[0] = v.clone()))
                        )
                        .child(
                            text_field().label(copy::TV_LAST()).value(Prop::bind(move || field(1))).on_change(move |v: &String| typed.update(|t| t[1] = v.clone()))
                        )
                )
                .child(
                    date_picker().label(copy::TV_BIRTH()).value(props.birth).keys(split(copy::TV_KEYS())).weekdays(split(copy::TV_WEEKDAYS())).months(split(copy::TV_MONTHS())).variant(DatePickerVariant::Single)
                )
                .child(
                    masked_input().label(copy::TV_PASSPORT()).value(Prop::bind(move || field(2))).mask("#########").hint(copy::TV_PASSPORT_HINT()).on_change(move |v: &String| typed.update(|t| t[2] = v.clone()))
                )
        })
    })
}
