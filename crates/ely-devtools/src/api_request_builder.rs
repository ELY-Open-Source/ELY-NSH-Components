//! 1216 ApiRequestBuilder: a request to try: the method menu, the URL, a send key that spins while it runs, and a switch between the headers as key and value rows and the body. (compose 82517136)

use ely_nsh_base::{DropdownMenuVariant, KeyValueEditorVariant, LoadingButtonVariant, Size, StackVariant, TextFieldVariant, dropdown_menu, key_value_editor, loading_button, segmented_nav, stack, text_area, text_field};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ApiRequestBuilder`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ApiRequestBuilderProps {
    /// The URL to start from.
    #[prop(default)]
    pub url: Prop<SharedString>,
    /// The first headers, as KEY=VALUE.
    #[prop(default)]
    pub headers: Prop<Vec<SharedString>>,
    /// The first body.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The request is running.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// Table or ink header rows.
    #[prop(default)]
    pub variant: Prop<ApiRequestBuilderVariant>,
}

/// The looks of [`ApiRequestBuilder`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ApiRequestBuilderVariant {
    /// A table.
    #[default]
    Table,
    /// Ink.
    Ink,
}

/// What a [`ApiRequestBuilder`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ApiRequestBuilderEvent {
    /// The request was sent: the method's index, the URL, the headers as KEY=VALUE, the body.
    #[args(method, url, headers, body)]
    Send(u32, String, Vec<String>, String),
}

/// a request to try: the method menu, the URL, a send key that spins while it runs, and a switch between the headers as key and value rows and the body.
#[component]
pub fn ApiRequestBuilder(props: ApiRequestBuilderProps, cx: Scope<ApiRequestBuilderEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let method = signal(0u32);
            let tab = signal(0u32);
            let url = signal(props.url.get_untracked().to_string());
            effect(move || url.set(props.url.get().to_string()));
            let pairs = signal(props.headers.get_untracked().iter().map(|h| h.to_string()).collect::<Vec<_>>());
            effect(move || pairs.set(props.headers.get().iter().map(|h| h.to_string()).collect::<Vec<_>>()));
            let text = signal(props.body.get_untracked().to_string());
            effect(move || text.set(props.body.get().to_string()));
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let part = dynamic(move || if tab.get() == 0 {
                key_value_editor().title(copy::AB_HEADERS()).key_label(copy::AB_KEY()).value_label(copy::AB_VALUE()).pairs(pairs.get().into_iter().map(SharedString::from).collect::<Vec<_>>()).add(copy::AB_ADD()).remove(copy::AB_REMOVE()).duplicate(copy::AB_DUPLICATE())
                    .variant(match props.variant.get() { ApiRequestBuilderVariant::Table => KeyValueEditorVariant::Table, ApiRequestBuilderVariant::Ink => KeyValueEditorVariant::Ink })
                    .on_change(move |v: &Vec<String>| pairs.set(v.clone())).into_element()
            } else {
                text_area().label(copy::AB_BODY()).value(SharedString::from(text.get())).placeholder(copy::AB_BODY_HINT()).max(20000).on_change(move |v: &String| text.set(v.clone())).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            dropdown_menu().label(copy::AB_METHOD()).items(split(copy::AB_METHODS())).value(Prop::bind(move || method.get())).checked(copy::AB_CHECKED()).variant(DropdownMenuVariant::Field).size(Size::Small)
                                .trigger(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::AB_METHODS()).into_iter().nth(method.get() as usize).unwrap_or_default())))
                                .on_change(move |i: &u32| method.set(*i))
                        )
                        .child(
                            text_field().label(copy::AB_URL()).value(props.url).placeholder(copy::AB_URL_HINT()).variant(TextFieldVariant::Url).size(Size::Small).on_change(move |v: &String| url.set(v.clone()))
                        )
                        .child(
                            loading_button().label(copy::AB_SEND()).loading(props.loading).variant(LoadingButtonVariant::Primary).size(Size::Small)
                                .on_press(move || cx.emit(ApiRequestBuilderEvent::Send(method.get(), url.get(), pairs.get(), text.get())))
                        )
                )
                .child(
                    segmented_nav().label(copy::AB_PARTS()).items(split(copy::AB_TABS())).current(Prop::bind(move || tab.get())).size(Size::Small).on_change(move |i: &u32| tab.set(*i))
                        .counts(Prop::bind(move || vec![SharedString::from(pairs.with(|p| p.len()).to_string()), SharedString::from(text.with(|t| t.lines().count()).to_string())]))
                )
                .child(
                    part
                )
        })
    })
}
