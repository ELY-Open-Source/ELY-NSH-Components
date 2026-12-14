//! 2099 ControllerLayout: what each controller button does under the chosen scheme, the schemes to pick from, and the stick sensitivity. (compose d6285785)

use ely_nsh_base::{DescriptionListVariant, NumberRange, SliderVariant, StackVariant, description_list, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ControllerLayout`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ControllerLayoutProps {
    /// The control schemes.
    #[prop(default)]
    pub schemes: Prop<Vec<SharedString>>,
    /// Each scheme's action per button.
    #[prop(default)]
    pub actions: Prop<Vec<Vec<SharedString>>>,
    /// The chosen scheme.
    #[prop(default)]
    pub value: Prop<u32>,
    /// Stick sensitivity, 1 to 10.
    #[prop(default)]
    pub sensitivity: Prop<f64>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<ControllerLayoutVariant>,
}

/// The looks of [`ControllerLayout`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ControllerLayoutVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`ControllerLayout`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ControllerLayoutEvent {
    /// The scheme changed.
    #[args(scheme)]
    Scheme(u32),
}

/// what each controller button does under the chosen scheme, the schemes to pick from, and the stick sensitivity.
#[component]
pub fn ControllerLayout(props: ControllerLayoutProps, cx: Scope<ControllerLayoutEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let at = signal(props.value.get_untracked());
            effect(move || at.set(props.value.get()));
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::PD_SCHEME()).items(props.schemes).value(Prop::bind(move || at.get())).on_change(move |i: &u32| { at.set(*i); cx.emit(ControllerLayoutEvent::Scheme(*i)) })
                )
                .child(
                    description_list().title(copy::PD_TITLE()).terms(split(copy::PD_BUTTONS())).details(Prop::bind(move || props.actions.with(|a| a.get(at.get() as usize).cloned().unwrap_or_default())))
                        .variant(Prop::bind(move || match props.variant.get() { ControllerLayoutVariant::Rows => DescriptionListVariant::Rows, ControllerLayoutVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    slider().label(copy::PD_SENSITIVITY()).range(NumberRange::new(1.0, 10.0, 1.0)).format(copy::PD_LEVEL()).value(Prop::bind(move || vec![props.sensitivity.get()])).variant(SliderVariant::Steps)
                )
        })
    })
}
