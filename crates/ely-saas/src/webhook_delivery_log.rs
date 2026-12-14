//! 1129 WebhookDeliveryLog: what was sent to one endpoint: deliveries filtered by outcome with time, event, response code and duration, and the chosen one's payload as a tree with a key to send it again. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, DataTableVariant, JsonViewerVariant, Size, StackVariant, button, data_table, json_viewer, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WebhookDeliveryLog`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WebhookDeliveryLogProps {
    /// When each delivery went.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// Each delivery's event.
    #[prop(default)]
    pub events: Prop<Vec<SharedString>>,
    /// Each response code; 0 when none came.
    #[prop(default)]
    pub codes: Prop<Vec<u32>>,
    /// Each round trip in milliseconds.
    #[prop(default)]
    pub durations: Prop<Vec<f64>>,
    /// Each payload as JSON.
    #[prop(default)]
    pub payloads: Prop<Vec<SharedString>>,
    /// The payload as a tree or text.
    #[prop(default)]
    pub variant: Prop<WebhookDeliveryLogVariant>,
}

/// The looks of [`WebhookDeliveryLog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WebhookDeliveryLogVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// What a [`WebhookDeliveryLog`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WebhookDeliveryLogEvent {
    /// Sending a delivery again was asked for.
    #[args(delivery)]
    Redeliver(u32),
}

/// what was sent to one endpoint: deliveries filtered by outcome with time, event, response code and duration, and the chosen one's payload as a tree with a key to send it again.
#[component]
pub fn WebhookDeliveryLog(props: WebhookDeliveryLogProps, cx: Scope<WebhookDeliveryLogEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let outcome = signal(0u32);
            let chosen = signal(0usize);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let keep = move || props.codes.with(|c| c.iter().enumerate().filter(|(_, x)| match outcome.get() { 1 => (200..300).contains(*x), 2 => !(200..300).contains(*x), _ => true }).map(|(i, _)| i).collect::<Vec<_>>());
            let rows = move || keep().into_iter().map(|i| vec![props.times.with(|t| t.get(i).cloned().unwrap_or_default()), props.events.with(|e| e.get(i).cloned().unwrap_or_default()),
                SharedString::from(props.codes.with(|c| match c.get(i).copied().unwrap_or(0) { 0 => String::from("—"), x => x.to_string() })), SharedString::from(format!("{:.0} ms", props.durations.with(|d| d.get(i).copied().unwrap_or(0.0))))]).collect::<Vec<_>>();
            stack().variant(StackVariant::Column)
                .child(
                    segmented_control().label(copy::WD_FILTER()).items(split(copy::WD_OUTCOMES())).value(Prop::bind(move || outcome.get())).size(Size::Small).on_change(move |i: &u32| outcome.set(*i))
                )
                .child(
                    data_table().label(copy::WD_LABEL()).columns(split(copy::WD_COLUMNS())).rows(Prop::bind(rows)).empty(copy::WD_EMPTY()).sort(copy::WD_SORT()).variant(DataTableVariant::Striped).size(Size::Small)
                        .on_select(move |i: &u32| { if let Some(at) = keep().get(*i as usize) { chosen.set(*at) } })
                )
                .child(
                    json_viewer().label(copy::WD_PAYLOAD()).source(Prop::bind(move || props.payloads.with(|p| p.get(chosen.get()).cloned().unwrap_or_default()))).expand(copy::WD_EXPAND()).collapse(copy::WD_COLLAPSE()).copy(copy::WD_COPY()).copied(copy::WD_COPIED())
                        .variant(Prop::bind(move || match props.variant.get() { WebhookDeliveryLogVariant::Tree => JsonViewerVariant::Tree, WebhookDeliveryLogVariant::Text => JsonViewerVariant::Text }))
                )
                .child(
                    button().label(copy::WD_RESEND()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(WebhookDeliveryLogEvent::Redeliver(chosen.get() as u32)))
                )
        })
    })
}
