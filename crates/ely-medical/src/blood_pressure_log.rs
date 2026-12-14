//! 0915 BloodPressureLog: blood pressure readings: systolic and diastolic over time as lines, a new reading entered and added, and each reading in a table with its class from normal to stage 2. (compose 3d84b62d)

use ely_nsh_base::{ButtonVariant, DataTableVariant, LineChartVariant, NumberFieldVariant, NumberRange, StackVariant, button, data_table, line_chart, number_field, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BloodPressureLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BloodPressureLogProps {
    /// When each reading was taken.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Systolic, mmHg.
    #[prop(default)]
    pub systolic: Prop<Vec<f64>>,
    /// Diastolic, mmHg.
    #[prop(default)]
    pub diastolic: Prop<Vec<f64>>,
    /// Ledger or striped rows.
    #[prop(default)]
    pub variant: Prop<BloodPressureLogVariant>,
}

/// The looks of [`BloodPressureLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BloodPressureLogVariant {
    /// Ledger rows.
    #[default]
    Ledger,
    /// Striped rows.
    Striped,
}

/// What a [`BloodPressureLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BloodPressureLogEvent {
    /// A reading was added.
    #[args(systolic, diastolic)]
    Add(f64, f64),
}

/// blood pressure readings: systolic and diastolic over time as lines, a new reading entered and added, and each reading in a table with its class from normal to stage 2.
#[component]
pub fn BloodPressureLog(props: BloodPressureLogProps, cx: Scope<BloodPressureLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let log = signal(Vec::<(SharedString, f64, f64)>::new());
            effect(move || log.set(props.times.with(|t| t.iter().enumerate().map(|(i, x)| (x.clone(), props.systolic.with(|s| s.get(i).copied().unwrap_or(0.0)), props.diastolic.with(|d| d.get(i).copied().unwrap_or(0.0)))).collect())));
            let sys = signal(120.0f64);
            let dia = signal(80.0f64);
            let class = |s: f64, d: f64| if s >= 140.0 || d >= 90.0 { 3 } else if s >= 130.0 || d >= 80.0 { 2 } else if s >= 120.0 { 1 } else { 0 };
            stack().variant(StackVariant::Column)
                .child(
                    line_chart().label(copy::BP_CHART()).series(split(copy::BP_SERIES())).unit(copy::BP_MMHG()).variant(LineChartVariant::Line)
                        .ticks(Prop::bind(move || log.with(|l| l.iter().map(|x| x.0.clone()).collect::<Vec<_>>())))
                        .values(Prop::bind(move || log.with(|l| vec![l.iter().map(|x| x.1).collect::<Vec<_>>(), l.iter().map(|x| x.2).collect::<Vec<_>>()])))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            number_field().label(copy::BP_SYS()).value(Prop::bind(move || sys.get())).range(NumberRange::new(60.0, 260.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |x: &f64| sys.set(*x))
                        )
                        .child(
                            number_field().label(copy::BP_DIA()).value(Prop::bind(move || dia.get())).range(NumberRange::new(30.0, 160.0, 1.0)).variant(NumberFieldVariant::Stepper).on_change(move |x: &f64| dia.set(*x))
                        )
                        .child(
                            button().label(copy::BP_ADD()).variant(ButtonVariant::Primary).on_press(move || { log.update(|l| l.push((SharedString::from(copy::BP_NOW()), sys.get(), dia.get()))); cx.emit(BloodPressureLogEvent::Add(sys.get(), dia.get())) })
                        )
                )
                .child(
                    data_table().label(copy::BP_TABLE()).columns(split(copy::BP_COLUMNS())).empty(copy::BP_EMPTY())
                        .rows(Prop::bind(move || { let words = split(copy::BP_CLASSES()); log.with(|l| l.iter().rev().map(|x| vec![x.0.clone(), SharedString::from(format!("{:.0}/{:.0}", x.1, x.2)), words[class(x.1, x.2)].clone()]).collect::<Vec<_>>()) }))
                        .variant(Prop::bind(move || match props.variant.get() { BloodPressureLogVariant::Ledger => DataTableVariant::Ledger, BloodPressureLogVariant::Striped => DataTableVariant::Striped }))
                )
        })
    })
}
