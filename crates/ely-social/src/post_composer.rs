//! 1863 PostComposer: where a post is written: the writer's avatar beside the text with a character count, tools for photo, file, emoji and place, who may see it, and the post key. (compose 514165b9)

use ely_nsh_base::{AvatarVariant, FormVariant, IconGlyph, SegmentedControlVariant, Size, StackVariant, TextAreaVariant, avatar, form, segmented_control, stack, text_area, toolbar};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PostComposer`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PostComposerProps {
    /// Who is writing.
    #[prop(default)]
    pub author: Prop<SharedString>,
    /// Shown while it is empty.
    #[prop(default)]
    pub placeholder: Prop<SharedString>,
    /// The most characters.
    #[prop(default)]
    pub max: Prop<u32>,
    /// Who may see it.
    #[prop(default)]
    pub audiences: Prop<Vec<SharedString>>,
    /// A sheet or bare.
    #[prop(default)]
    pub variant: Prop<PostComposerVariant>,
}

/// The looks of [`PostComposer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PostComposerVariant {
    /// A sheet.
    #[default]
    Sheet,
    /// Bare.
    Bare,
}

/// What a [`PostComposer`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PostComposerEvent {
    /// The post was sent.
    #[args(text)]
    Post(String),
    /// A tool was pressed: 0 photo, 1 file, 2 emoji, 3 place.
    #[args(tool)]
    Tool(u32),
}

/// where a post is written: the writer's avatar beside the text with a character count, tools for photo, file, emoji and place, who may see it, and the post key.
#[component]
pub fn PostComposer(props: PostComposerProps, cx: Scope<PostComposerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let draft = signal(SharedString::default());
            let audience = signal(0u32);
            form().title(copy::PO_TITLE()).submit(copy::PO_POST()).reset(copy::PO_CLEAR())
                .variant(Prop::bind(move || match props.variant.get() { PostComposerVariant::Sheet => FormVariant::Sheet, PostComposerVariant::Bare => FormVariant::Bare }))
                .on_submit(move || cx.emit(PostComposerEvent::Post(draft.get_untracked().to_string())))
                .on_reset(move || draft.set(SharedString::default()))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.author).variant(AvatarVariant::Round)
                        )
                        .child(
                            text_area().label(copy::PO_LABEL()).value(draft).placeholder(props.placeholder).max(props.max).variant(TextAreaVariant::Grow)
                                .on_change(move |v: &String| draft.set(v.clone().into()))
                        )
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            toolbar().label(copy::PO_TOOLS_LABEL()).tools(split(copy::PO_TOOLS())).glyphs(vec![IconGlyph::Camera, IconGlyph::Attach, IconGlyph::Smile, IconGlyph::Pin]).groups(split(copy::PO_GROUP())).members(vec![0, 0, 0, 0]).more(copy::PO_MORE()).size(Size::Small)
                                .on_use(move |i: &u32| cx.emit(PostComposerEvent::Tool(*i)))
                        )
                        .child(
                            segmented_control().label(copy::PO_AUDIENCE()).items(props.audiences).value(audience).variant(SegmentedControlVariant::Outline).size(Size::Small)
                                .on_change(move |i: &u32| audience.set(*i))
                        )
                )
        })
    })
}
