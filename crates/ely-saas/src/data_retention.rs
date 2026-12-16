//! 1137 DataRetention: how long each kind of record is kept: a kind picked, its days dragged on a slider, the policy for every kind in a list, and a warning that older records are deleted for good. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, CalloutVariant, DescriptionListVariant, NumberRange, Size, SliderVariant, StackVariant, button, callout, description_list, segmented_control, slider, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DataRetention`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DataRetentionProps {
    /// The kinds of record.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// The days each kind is kept.
    #[prop(default)]
    pub days: Prop<Vec<f64>>,
    /// The most days allowed.
    #[prop(default)]
    pub max: Prop<f64>,
    /// A bar or stepped slider.
    #[prop(default)]
    pub variant: Prop<DataRetentionVariant>,
}

/// The looks of [`DataRetention`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DataRetentionVariant {
    /// A bar.
    #[default]
    Bar,
    /// Steps.
    Steps,
}

/// What a [`DataRetention`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DataRetentionEvent {
    /// The policy was saved.
    #[args(days)]
    Save(Vec<f64>),
}

/// how long each kind of record is kept: a kind picked, its days dragged on a slider, the policy for every kind in a list, and a warning that older records are deleted for good.
#[component]
pub fn DataRetention(props: DataRetentionProps, cx: Scope<DataRetentionEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let kind = signal(0u32);
            let days = signal(None::<Vec<f64>>);
            let all = move || days.get().unwrap_or_else(|| props.days.get());
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::DT_KIND()).items(props.kinds).value(Prop::bind(move || kind.get())).size(Size::Small).on_change(move |i: &u32| kind.set(*i))
                )
                .child(
                    slider().label(copy::DT_KEEP()).format(copy::DT_FORMAT()).range(Prop::bind(move || NumberRange::new(1.0, props.max.get(), 1.0)))
                        .value(Prop::bind(move || vec![all().get(kind.get() as usize).copied().unwrap_or(1.0)]))
                        .variant(Prop::bind(move || match props.variant.get() { DataRetentionVariant::Bar => SliderVariant::Bar, DataRetentionVariant::Steps => SliderVariant::Steps }))
                        .on_change(move |v: &Vec<f64>| { if let Some(x) = v.first() { let mut a = all(); if let Some(d) = a.get_mut(kind.get() as usize) { *d = *x } days.set(Some(a)) } })
                )
                .child(
                    description_list().title(copy::DT_POLICY()).terms(props.kinds).variant(DescriptionListVariant::Cells)
                        .details(Prop::bind(move || all().into_iter().map(|d| SharedString::from(copy::DT_DAYS().replace("{n}", &format!("{d:.0}")))).collect::<Vec<_>>()))
                )
                .child(
                    callout().title(copy::DT_WARN()).body(copy::DT_WARN_BODY()).variant(CalloutVariant::Warning)
                )
                .child(
                    button().label(copy::DT_SAVE()).variant(ButtonVariant::Primary).on_press(move || cx.emit(DataRetentionEvent::Save(all())))
                )
        })
    })
}
