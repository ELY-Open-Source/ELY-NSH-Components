//! 1894 LinkInBio: the links on a profile, one key each with its site under it, numbered down the column, and an add key for the owner. (compose 514165b9)

use ely_nsh_base::{ButtonVariant, CaptionVariant, CodeVariant, HeadingVariant, StackVariant, button, caption, code, heading, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LinkInBio`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LinkInBioProps {
    /// Each link's title.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each link's address.
    #[prop(default)]
    pub urls: Prop<Vec<SharedString>>,
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<LinkInBioVariant>,
}

/// The looks of [`LinkInBio`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LinkInBioVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`LinkInBio`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LinkInBioEvent {
    /// A link was opened.
    #[args(link)]
    Open(u32),
    /// The add key was pressed.
    Add,
}

/// the links on a profile, one key each with its site under it, numbered down the column, and an add key for the owner.
#[component]
pub fn LinkInBio(props: LinkInBioProps, cx: Scope<LinkInBioEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let keys = dynamic(move || stack().variant(StackVariant::Column).children(props.titles.get().into_iter().enumerate().map(move |(i, t)| stack().variant(StackVariant::Row)
              .child(code().text(SharedString::from(format!("{:02}", i + 1))).variant(CodeVariant::Muted))
              .child(stack().variant(StackVariant::Column)
                .child(button().label(t).variant(match props.variant.get() { LinkInBioVariant::Outline => ButtonVariant::Outline, LinkInBioVariant::Primary => ButtonVariant::Primary }).on_press(move || cx.emit(LinkInBioEvent::Open(i as u32))))
                .child(caption().text(props.urls.with(|u| u.get(i).cloned().unwrap_or_default())).variant(CaptionVariant::Note))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::LI_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    keys
                )
                .child(
                    button().label(copy::LI_ADD()).variant(ButtonVariant::Quiet).on_press(move || cx.emit(LinkInBioEvent::Add))
                )
        })
    })
}
