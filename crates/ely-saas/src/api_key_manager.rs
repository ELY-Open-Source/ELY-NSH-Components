//! 1097 ApiKeyManager: API keys: a table of each key's name, prefix, scopes and last use, and a row to make another with its scopes, shown once in full with a warning to copy it. (compose 3f0af7ff)

use ely_nsh_base::{ButtonVariant, CalloutVariant, ChipSelectVariant, CodeVariant, DataTableVariant, Size, StackVariant, button, callout, chip_select, code, copy_button, data_table, stack, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApiKeyManager`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApiKeyManagerProps {
    /// The keys.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// The first characters of each key.
    #[prop(default)]
    pub prefixes: Prop<Vec<SharedString>>,
    /// Each key's scopes, joined.
    #[prop(default)]
    pub scopes: Prop<Vec<SharedString>>,
    /// When each was last used.
    #[prop(default)]
    pub used: Prop<Vec<SharedString>>,
    /// The key just made, in full; empty shows none.
    #[prop(default)]
    pub fresh: Prop<SharedString>,
    /// Outlined, striped or ledger table.
    #[prop(default)]
    pub variant: Prop<ApiKeyManagerVariant>,
}

/// The looks of [`ApiKeyManager`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApiKeyManagerVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Striped.
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ApiKeyManager`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApiKeyManagerEvent {
    /// A key was asked for.
    #[args(name, scopes)]
    Create(String, Vec<String>),
    /// A key's row was chosen.
    #[args(key)]
    Open(u32),
}

/// API keys: a table of each key's name, prefix, scopes and last use, and a row to make another with its scopes, shown once in full with a warning to copy it.
#[component]
pub fn ApiKeyManager(props: ApiKeyManagerProps, cx: Scope<ApiKeyManagerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let name = signal(String::new());
            let picked = signal(Vec::<String>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let rows = move || props.names.with(|n| n.iter().enumerate().map(|(i, x)| vec![x.clone(), props.prefixes.with(|p| p.get(i).cloned().unwrap_or_default()), props.scopes.with(|s| s.get(i).cloned().unwrap_or_default()), props.used.with(|u| u.get(i).cloned().unwrap_or_default())]).collect::<Vec<_>>());
            let shown = dynamic(move || if props.fresh.get().is_empty() { stack().variant(StackVariant::Column).into_element() } else { stack().variant(StackVariant::Column)
                .child(callout().title(copy::AK_ONCE()).body(copy::AK_ONCE_BODY()).variant(CalloutVariant::Warning))
                .child(stack().variant(StackVariant::Row).child(code().text(props.fresh.get()).variant(CodeVariant::Ink)).child(copy_button().value(props.fresh.get()).label(copy::AK_COPY()).size(Size::Small))).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    data_table().label(copy::AK_LABEL()).columns(split(copy::AK_COLUMNS())).rows(Prop::bind(rows)).empty(copy::AK_EMPTY()).sort(copy::AK_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ApiKeyManagerVariant::Outline => DataTableVariant::Outline, ApiKeyManagerVariant::Striped => DataTableVariant::Striped, ApiKeyManagerVariant::Ledger => DataTableVariant::Ledger }))
                        .on_select(move |i: &u32| cx.emit(ApiKeyManagerEvent::Open(*i)))
                )
                .child(
                    text_field().label(copy::AK_NAME()).placeholder(copy::AK_NAME_HINT()).size(Size::Small).on_change(move |v: &String| name.set(v.clone()))
                )
                .child(
                    chip_select().label(copy::AK_SCOPES()).items(split(copy::AK_SCOPE_NAMES())).value(Prop::bind(move || picked.get().into_iter().map(SharedString::from).collect::<Vec<_>>())).variant(ChipSelectVariant::Outline).size(Size::Small).on_change(move |v: &Vec<String>| picked.set(v.clone()))
                )
                .child(
                    button().label(copy::AK_CREATE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ApiKeyManagerEvent::Create(name.get(), picked.get())))
                )
                .child(
                    shown
                )
        })
    })
}
