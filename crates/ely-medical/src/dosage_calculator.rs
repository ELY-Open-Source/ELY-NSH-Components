//! 0901 DosageCalculator: a weight-based dose: weight, dose per kilogram and the concentration in, the dose in milligrams and the volume in millilitres out, a warning above the maximum, and a key to use it. (compose 7c58d73b)

use ely_nsh_base::{ButtonVariant, CalloutVariant, NumberFieldVariant, NumberRange, PanelVariant, Size, StackVariant, button, callout, number_display, number_field, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DosageCalculator`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DosageCalculatorProps {
    /// The medicine.
    #[prop(default)]
    pub drug: Prop<SharedString>,
    /// The most milligrams in one dose.
    #[prop(default)]
    pub max: Prop<f64>,
    /// Spin or stepper fields.
    #[prop(default)]
    pub variant: Prop<DosageCalculatorVariant>,
}

/// The looks of [`DosageCalculator`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DosageCalculatorVariant {
    /// Stepper fields.
    #[default]
    Stepper,
    /// Spin fields.
    Spin,
}

/// What a [`DosageCalculator`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DosageCalculatorEvent {
    /// The dose was used.
    #[args(milligrams, millilitres)]
    Use(f64, f64),
}

/// a weight-based dose: weight, dose per kilogram and the concentration in, the dose in milligrams and the volume in millilitres out, a warning above the maximum, and a key to use it.
#[component]
pub fn DosageCalculator(props: DosageCalculatorProps, cx: Scope<DosageCalculatorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let weight = signal(20.0f64);
            let per_kg = signal(15.0f64);
            let conc = signal(24.0f64);
            let mg = move || weight.get() * per_kg.get();
            let ml = move || if conc.get() > 0.0 { mg().min(props.max.get()) / conc.get() } else { 0.0 };
            let look = move || match props.variant.get() { DosageCalculatorVariant::Stepper => NumberFieldVariant::Stepper, DosageCalculatorVariant::Spin => NumberFieldVariant::Spin };
            let over = dynamic(move || if mg() > props.max.get() { callout().title(copy::DO_OVER()).body(SharedString::from(copy::DO_OVER_BODY().replace("{max}", &format!("{:.0}", props.max.get())))).variant(CalloutVariant::Warning).into_element() } else { stack().into_element() });
            panel().title(props.drug).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::DO_WEIGHT()).value(Prop::bind(move || weight.get())).range(NumberRange::new(0.5, 250.0, 0.5)).units(vec![SharedString::from(copy::DO_KG())]).variant(Prop::bind(look)).on_change(move |x: &f64| weight.set(*x))
                        )
                        .child(
                            number_field().label(copy::DO_PER_KG()).value(Prop::bind(move || per_kg.get())).range(NumberRange::new(0.0, 100.0, 0.5)).units(vec![SharedString::from(copy::DO_MG_KG())]).variant(Prop::bind(look)).on_change(move |x: &f64| per_kg.set(*x))
                        )
                        .child(
                            number_field().label(copy::DO_CONC()).value(Prop::bind(move || conc.get())).range(NumberRange::new(0.1, 500.0, 0.1)).units(vec![SharedString::from(copy::DO_MG_ML())]).variant(Prop::bind(look)).on_change(move |x: &f64| conc.set(*x))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_display().label(copy::DO_DOSE()).value(Prop::bind(move || mg().min(props.max.get()))).decimals(0).unit(copy::DO_MG()).size(Size::Large)
                        )
                        .child(
                            number_display().label(copy::DO_VOLUME()).value(Prop::bind(ml)).decimals(1).unit(copy::DO_ML()).size(Size::Large)
                        )
                )
                .child(
                    over
                )
                .child(
                    button().label(copy::DO_USE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DosageCalculatorEvent::Use(mg().min(props.max.get()), ml())))
                )
        })
    })
}
