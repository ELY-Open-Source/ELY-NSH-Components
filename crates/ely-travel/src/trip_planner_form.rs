//! 1766 TripPlannerForm: planning a trip: from and to with a key to swap them, leave now, depart at or arrive by, the time, the modes to use, and a key to plan. (compose f117ead0)

use ely_nsh_base::{ChipSelectVariant, FormVariant, IconButtonVariant, IconGlyph, SegmentedControlVariant, StackVariant, TimePickerVariant, chip_select, form, icon_button, segmented_control, stack, text_field, time_picker};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TripPlannerForm`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TripPlannerFormProps {
    /// Where from.
    #[prop(default)]
    pub from: Prop<SharedString>,
    /// Where to.
    #[prop(default)]
    pub to: Prop<SharedString>,
    /// The time, `09:30`.
    #[prop(default)]
    pub time: Prop<SharedString>,
    /// The modes to use.
    #[prop(default)]
    pub modes: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<TripPlannerFormVariant>,
}

/// The looks of [`TripPlannerForm`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TripPlannerFormVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// A bare form.
    Bare,
}

/// What a [`TripPlannerForm`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TripPlannerFormEvent {
    /// Plan was pressed: `from > to`.
    #[args(route)]
    Plan(String),
}

/// planning a trip: from and to with a key to swap them, leave now, depart at or arrive by, the time, the modes to use, and a key to plan.
#[component]
pub fn TripPlannerForm(props: TripPlannerFormProps, cx: Scope<TripPlannerFormEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let start = signal(props.from.get_untracked().to_string());
            effect(move || start.set(props.from.get().to_string()));
            let end = signal(props.to.get_untracked().to_string());
            effect(move || end.set(props.to.get().to_string()));
            form().title(copy::TF_TITLE()).submit(copy::TF_PLAN()).reset(copy::TF_RESET())
                .variant(Prop::bind(move || match props.variant.get() { TripPlannerFormVariant::Sheet => FormVariant::Sheet, TripPlannerFormVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(TripPlannerFormEvent::Plan(format!("{} > {}", start.get_untracked(), end.get_untracked()))))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            text_field().label(copy::TF_FROM()).value(Prop::bind(move || SharedString::from(start.get()))).placeholder(copy::TF_FROM_HINT()).on_change(move |v: &String| start.set(v.clone()))
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::TF_SWAP()).variant(IconButtonVariant::Quiet).on_press(move || { let a = start.get_untracked(); start.set(end.get_untracked()); end.set(a) })
                        )
                        .child(
                            text_field().label(copy::TF_TO()).value(Prop::bind(move || SharedString::from(end.get()))).placeholder(copy::TF_TO_HINT()).on_change(move |v: &String| end.set(v.clone()))
                        )
                )
                .child(
                    segmented_control().label(copy::TF_WHEN()).items(split(copy::TF_WHENS())).value(0u32).variant(SegmentedControlVariant::Outline)
                )
                .child(
                    time_picker().label(copy::TF_TIME()).value(props.time).variant(TimePickerVariant::Box)
                )
                .child(
                    chip_select().label(copy::TF_MODES()).items(split(copy::TF_MODE_LIST())).value(props.modes).variant(ChipSelectVariant::Outline)
                )
        })
    })
}
