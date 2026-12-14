//! 2537 RegenerateControls: the controls under a reply: which version of it you are on, a key to write it again or rewrite it shorter, longer or plainer, and a key to copy it. (compose 56501100)

use ely_nsh_base::{CopyButtonVariant, PaginationVariant, Size, SplitButtonVariant, StackVariant, copy_button, pagination, split_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RegenerateControls`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RegenerateControlsProps {
    /// The reply.
    #[prop(default)]
    pub text: Prop<SharedString>,
    /// The version shown, from 1.
    #[prop(default)]
    pub version: Prop<u32>,
    /// How many versions there are.
    #[prop(default)]
    pub versions: Prop<u32>,
    /// Outline, primary or accent.
    #[prop(default)]
    pub variant: Prop<RegenerateControlsVariant>,
}

/// The looks of [`RegenerateControls`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RegenerateControlsVariant {
    /// Outline.
    #[default]
    Outline,
    /// Primary.
    Primary,
    /// Accent.
    Accent,
}

/// What a [`RegenerateControls`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RegenerateControlsEvent {
    /// Regenerate was pressed.
    Regenerate,
    /// A rewrite was picked.
    #[args(style)]
    Rewrite(u32),
    /// A version was picked.
    #[args(version)]
    Version(u32),
}

/// the controls under a reply: which version of it you are on, a key to write it again or rewrite it shorter, longer or plainer, and a key to copy it.
#[component]
pub fn RegenerateControls(props: RegenerateControlsProps, cx: Scope<RegenerateControlsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Row)
                .child(
                    pagination().page(props.version).total(props.versions).label(copy::RG_VERSIONS()).previous(copy::RG_PREVIOUS()).next(copy::RG_NEXT()).page_label(copy::RG_PAGE()).ellipsis(copy::RG_ELLIPSIS())
                        .variant(PaginationVariant::Compact).on_change(move |i: &u32| cx.emit(RegenerateControlsEvent::Version(*i)))
                )
                .child(
                    split_button().label(copy::RG_AGAIN()).items(split(copy::RG_STYLES())).more(copy::RG_OPTIONS()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { RegenerateControlsVariant::Outline => SplitButtonVariant::Outline, RegenerateControlsVariant::Primary => SplitButtonVariant::Primary, RegenerateControlsVariant::Accent => SplitButtonVariant::Accent }))
                        .on_press(move || cx.emit(RegenerateControlsEvent::Regenerate))
                        .on_select(move |i: &u32| cx.emit(RegenerateControlsEvent::Rewrite(*i)))
                )
                .child(
                    copy_button().value(props.text).label(copy::RG_COPY()).variant(CopyButtonVariant::Quiet).size(Size::Small)
                )
        })
    })
}
