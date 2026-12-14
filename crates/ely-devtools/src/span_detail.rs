//! 1202 SpanDetail: one span: its name with an ok or error badge and a key to copy its ID, its service, operation, start and duration, and its attributes as a JSON tree. (compose 849b3d11)

use ely_nsh_base::{BadgeVariant, CopyButtonVariant, DescriptionListVariant, HeadingVariant, JsonViewerVariant, Size, StackVariant, badge, copy_button, description_list, heading, json_viewer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`SpanDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct SpanDetailProps {
    /// The span's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The span ID.
    #[prop(default)]
    pub id: Prop<SharedString>,
    /// 0 ok, 1 error.
    #[prop(default)]
    pub status: Prop<u32>,
    /// Service, operation, start, duration.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The attributes as JSON.
    #[prop(default)]
    pub attributes: Prop<SharedString>,
    /// A tree or text.
    #[prop(default)]
    pub variant: Prop<SpanDetailVariant>,
}

/// The looks of [`SpanDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum SpanDetailVariant {
    /// A tree.
    #[default]
    Tree,
    /// Text.
    Text,
}

/// one span: its name with an ok or error badge and a key to copy its ID, its service, operation, start and duration, and its attributes as a JSON tree.
#[component]
pub fn SpanDetail(props: SpanDetailProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Section)
                        )
                        .child(
                            badge().size(Size::Small).label(Prop::bind(move || SharedString::from(ely_nsh_base::copy::parts(copy::SP_STATUS()).into_iter().nth(props.status.get().min(1) as usize).unwrap_or_default())))
                                .variant(Prop::bind(move || if props.status.get() == 0 { BadgeVariant::Outline } else { BadgeVariant::Live }))
                        )
                        .child(
                            copy_button().value(props.id).label(copy::SP_COPY_ID()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                        )
                )
                .child(
                    description_list().title(copy::SP_ABOUT()).terms(split(copy::SP_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                )
                .child(
                    json_viewer().label(copy::SP_ATTRS()).source(props.attributes).expand(copy::SP_EXPAND()).collapse(copy::SP_COLLAPSE()).copy(copy::SP_COPY()).copied(copy::SP_COPIED())
                        .variant(Prop::bind(move || match props.variant.get() { SpanDetailVariant::Tree => JsonViewerVariant::Tree, SpanDetailVariant::Text => JsonViewerVariant::Text }))
                )
        })
    })
}
