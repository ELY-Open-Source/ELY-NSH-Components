//! 1217 ResponseViewer: what came back: the status code with its class, the time and size, and a switch between the body as a JSON tree and the headers. (compose 849b3d11)

use ely_nsh_base::{BadgeVariant, DescriptionListVariant, JsonViewerVariant, Size, StackVariant, badge, description_list, json_viewer, kpi_strip, segmented_control, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ResponseViewer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ResponseViewerProps {
    /// The HTTP status code.
    #[prop(default)]
    pub status: Prop<u32>,
    /// How long it took.
    #[prop(default)]
    pub millis: Prop<f64>,
    /// The body's size.
    #[prop(default)]
    pub bytes: Prop<f64>,
    /// The body, as JSON.
    #[prop(default)]
    pub body: Prop<SharedString>,
    /// The headers, as Name: value.
    #[prop(default)]
    pub headers: Prop<Vec<SharedString>>,
    /// A tree or text body.
    #[prop(default)]
    pub variant: Prop<ResponseViewerVariant>,
}

/// The looks of [`ResponseViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ResponseViewerVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// what came back: the status code with its class, the time and size, and a switch between the body as a JSON tree and the headers.
#[component]
pub fn ResponseViewer(props: ResponseViewerProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let tab = signal(0u32);
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let part = dynamic(move || if tab.get() == 0 {
                json_viewer().label(copy::RE_BODY()).source(props.body.get()).expand(copy::RE_EXPAND()).collapse(copy::RE_COLLAPSE()).copy(copy::RE_COPY()).copied(copy::RE_COPIED())
                    .variant(match props.variant.get() { ResponseViewerVariant::Tree => JsonViewerVariant::Tree, ResponseViewerVariant::Text => JsonViewerVariant::Text }).into_element()
            } else {
                description_list().title("").variant(DescriptionListVariant::Rows)
                    .terms(props.headers.with(|h| h.iter().map(|x| SharedString::from(x.split_once(": ").map(|p| p.0).unwrap_or(x).to_string())).collect::<Vec<_>>()))
                    .details(props.headers.with(|h| h.iter().map(|x| SharedString::from(x.split_once(": ").map(|p| p.1).unwrap_or("").to_string())).collect::<Vec<_>>())).into_element()
            });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            badge().label(Prop::bind(move || SharedString::from(props.status.get().to_string())))
                                .variant(Prop::bind(move || match props.status.get() / 100 { 2 => BadgeVariant::Accent, 3 => BadgeVariant::Outline, 4 => BadgeVariant::Ink, _ => BadgeVariant::Live }))
                        )
                        .child(
                            kpi_strip().label(copy::RE_STATS()).items(split(copy::RE_STAT_NAMES()))
                                .values(Prop::bind(move || vec![SharedString::from(copy::RE_MS().replace("{n}", &format!("{:.0}", props.millis.get()))), SharedString::from(copy::RE_KB().replace("{n}", &format!("{:.1}", props.bytes.get() / 1024.0)))]))
                        )
                )
                .child(
                    segmented_control().label(copy::RE_SHOW()).items(split(copy::RE_TABS())).value(Prop::bind(move || tab.get())).size(Size::Small).on_change(move |i: &u32| tab.set(*i))
                )
                .child(
                    part
                )
        })
    })
}
