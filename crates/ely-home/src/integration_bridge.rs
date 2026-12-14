//! 1613 IntegrationBridge: linking the home to another platform: the platform, its settings as key and value pairs, and a key to connect. (compose 7fde77d6)

use ely_nsh_base::{ButtonVariant, KeyValueEditorVariant, Size, StackVariant, button, dropdown_menu, key_value_editor, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`IntegrationBridge`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct IntegrationBridgeProps {
    /// The platform chosen.
    #[prop(default)]
    pub service: Prop<u32>,
    /// The settings, as KEY=VALUE.
    #[prop(default)]
    pub pairs: Prop<Vec<SharedString>>,
    /// A table or ink editor.
    #[prop(default)]
    pub variant: Prop<IntegrationBridgeVariant>,
}

/// The looks of [`IntegrationBridge`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum IntegrationBridgeVariant {
    /// A table.
    #[default]
    Table,
    /// Ink.
    Ink,
}

/// What a [`IntegrationBridge`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum IntegrationBridgeEvent {
    /// Another platform was chosen.
    #[args(index)]
    Service(u32),
    /// The settings changed.
    #[args(pairs)]
    Pairs(Vec<String>),
    /// Connect was pressed.
    Connect,
}

/// linking the home to another platform: the platform, its settings as key and value pairs, and a key to connect.
#[component]
pub fn IntegrationBridge(props: IntegrationBridgeProps, cx: Scope<IntegrationBridgeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    dropdown_menu().label(copy::IB_SERVICE()).trigger(copy::IB_SERVICE()).items(split(copy::IB_SERVICES())).value(props.service).checked(copy::IB_CHECKED()).on_change(move |i: &u32| cx.emit(IntegrationBridgeEvent::Service(*i)))
                )
                .child(
                    key_value_editor().title(copy::IB_SETTINGS()).key_label(copy::IB_KEY()).value_label(copy::IB_VALUE()).pairs(props.pairs).add(copy::IB_ADD()).remove(copy::IB_REMOVE()).duplicate(copy::IB_DUPLICATE())
                        .variant(Prop::bind(move || match props.variant.get() { IntegrationBridgeVariant::Table => KeyValueEditorVariant::Table, IntegrationBridgeVariant::Ink => KeyValueEditorVariant::Ink }))
                        .on_change(move |v: &Vec<String>| cx.emit(IntegrationBridgeEvent::Pairs(v.clone())))
                )
                .child(
                    button().label(copy::IB_CONNECT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(IntegrationBridgeEvent::Connect))
                )
        })
    })
}
