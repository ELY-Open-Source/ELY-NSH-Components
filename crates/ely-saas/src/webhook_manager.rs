//! 1128 WebhookManager: where a workspace sends events: endpoints in a table with how many events each takes and whether it is delivering, and a form to add one by address and events. (compose ffc44666)

use ely_nsh_base::{ButtonVariant, DataTableVariant, FormSectionVariant, Size, StackVariant, TextFieldVariant, button, chip_select, data_table, form_section, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WebhookManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WebhookManagerProps {
    /// The endpoints.
    #[prop(default)]
    pub urls: Prop<Vec<SharedString>>,
    /// The events each endpoint takes.
    #[prop(default)]
    pub events: Prop<Vec<Vec<SharedString>>>,
    /// Each endpoint's state: 0 delivering, 1 failing, 2 paused.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Every event that can be sent.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<WebhookManagerVariant>,
}

/// The looks of [`WebhookManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WebhookManagerVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`WebhookManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WebhookManagerEvent {
    /// An endpoint was added.
    #[args(url, events)]
    Add(String, Vec<String>),
    /// An endpoint was opened.
    #[args(endpoint)]
    Open(u32),
}

/// where a workspace sends events: endpoints in a table with how many events each takes and whether it is delivering, and a form to add one by address and events.
#[component]
pub fn WebhookManager(props: WebhookManagerProps, cx: Scope<WebhookManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let url = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.urls.with(|u| u.iter().enumerate().map(|(i, x)| vec![x.clone(), SharedString::from(props.events.with(|e| e.get(i).map(|v| v.len()).unwrap_or(0)).to_string()),
                SharedString::from(ely_nsh_base::copy::parts(copy::WH_STATES()).into_iter().nth(props.states.with(|s| s.get(i).copied().unwrap_or(0)) as usize).unwrap_or_default())]).collect::<Vec<_>>());
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::WH_LABEL()).columns(split(copy::WH_COLUMNS())).rows(Prop::bind(rows)).empty(copy::WH_EMPTY()).sort(copy::WH_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { WebhookManagerVariant::Outline => DataTableVariant::Outline, WebhookManagerVariant::Striped => DataTableVariant::Striped, WebhookManagerVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(WebhookManagerEvent::Open(*i)))
                )
                .child(
                    form_section().title(copy::WH_NEW()).description(copy::WH_NEW_HINT()).expanded(true).expand(copy::WH_EXPAND()).collapse(copy::WH_COLLAPSE()).variant(FormSectionVariant::Card)
                        .child(
                            text_field().label(copy::WH_URL()).placeholder(copy::WH_URL_HINT()).variant(TextFieldVariant::Url).size(Size::Small).on_change(move |v: &String| url.set(v.clone()))
                        )
                        .child(
                            chip_select().label(copy::WH_EVENTS()).items(props.kinds).value(Prop::bind(move || picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                        )
                        .child(
                            button().label(copy::WH_ADD()).variant(ButtonVariant::Primary).size(Size::Small).disabled(Prop::bind(move || url.get().is_empty() || picked.get().is_empty())).on_press(move || cx.emit(WebhookManagerEvent::Add(url.get(), picked.get())))
                        )
                )
        })
    })
}
