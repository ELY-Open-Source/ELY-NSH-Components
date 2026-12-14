//! 1206 AlertRuleEditor: a rule that raises an alert: its name, the metric, above or below, the threshold, the severity and the channels to notify, saved as one form. (compose 849b3d11)

use ely_nsh_base::{CheckboxGroupVariant, FormVariant, NumberRange, RadioGroupVariant, SelectItem, Size, checkbox_group, form, number_field, radio_group, segmented_control, select, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AlertRuleEditor`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AlertRuleEditorProps {
    /// The metrics a rule can watch.
    #[prop(default)]
    pub metrics: Prop<Vec<SharedString>>,
    /// The channels a rule can notify.
    #[prop(default)]
    pub channels: Prop<Vec<SharedString>>,
    /// A sheet or bare form.
    #[prop(default)]
    pub variant: Prop<AlertRuleEditorVariant>,
}

/// The looks of [`AlertRuleEditor`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlertRuleEditorVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`AlertRuleEditor`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertRuleEditorEvent {
    /// The rule was saved: comparison 0 above, 1 below; severity 0 info, 1 warning, 2 critical.
    #[args(name, metric, comparison, threshold, severity)]
    Save(String, u32, u32, f64, u32),
}

/// a rule that raises an alert: its name, the metric, above or below, the threshold, the severity and the channels to notify, saved as one form.
#[component]
pub fn AlertRuleEditor(props: AlertRuleEditorProps, cx: Scope<AlertRuleEditorEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let metric = signal(0u32);
            let op = signal(0u32);
            let limit = signal(0.0f64);
            let level = signal(1u32);
            let tried = signal(false);
            let picked = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let bad = move || tried.get() && name.with(|n| n.trim().is_empty());
            form().title(copy::AR_TITLE()).submit(copy::AR_SAVE()).reset(copy::AR_RESET()).invalid(Prop::bind(bad))
                .message(Prop::bind(move || SharedString::from(if bad() { copy::AR_NEED_NAME() } else { SharedString::default() })))
                .variant(Prop::bind(move || match props.variant.get() { AlertRuleEditorVariant::Sheet => FormVariant::Sheet, AlertRuleEditorVariant::Bare => FormVariant::Bare }))
                .on_submit(move || { tried.set(true); if !name.with(|n| n.trim().is_empty()) { cx.emit(AlertRuleEditorEvent::Save(name.get(), metric.get(), op.get(), limit.get(), level.get())) } })
                .on_reset(move || { tried.set(false); picked.set(Vec::new()) })
                .child(
                    text_field().label(copy::AR_NAME()).placeholder(copy::AR_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    select().label(copy::AR_METRIC()).placeholder(copy::AR_PICK()).clear("").size(Size::Small)
                        .items(Prop::bind(move || props.metrics.with(|m| m.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>())))
                        .value(Prop::bind(move || Some(SharedString::from(metric.get().to_string()))))
                        .on_change(move |v: &String| { if let Ok(i) = v.parse::<u32>() { metric.set(i) } })
                )
                .child(
                    segmented_control().label(copy::AR_WHEN()).items(split(copy::AR_OPS())).value(Prop::bind(move || op.get())).size(Size::Small).on_change(move |i: &u32| op.set(*i))
                )
                .child(
                    number_field().label(copy::AR_LIMIT()).hint(copy::AR_LIMIT_HINT()).value(Prop::bind(move || limit.get())).range(NumberRange::new(0.0, 1_000_000.0, 1.0)).size(Size::Small).on_change(move |v: &f64| limit.set(*v))
                )
                .child(
                    radio_group().label(copy::AR_SEVERITY()).items(split(copy::AR_LEVELS())).value(Prop::bind(move || level.get())).variant(RadioGroupVariant::List).size(Size::Small).on_change(move |i: &u32| level.set(*i))
                )
                .child(
                    checkbox_group().label(copy::AR_NOTIFY()).items(props.channels).value(Prop::bind(move || picked.get())).variant(CheckboxGroupVariant::List).size(Size::Small)
                        .on_change(move |v: &Vec<String>| picked.set(v.iter().map(|x| SharedString::from(x.clone())).collect()))
                )
        })
    })
}
