//! 2205 AssetDetail: one asset: its name and tag, its picture, its specifications, and keys to raise a work order or see its history. (compose 0b56c0d9)

use ely_nsh_base::{DescriptionListVariant, HeadingVariant, ImageVariant, StackVariant, button_group, description_list, heading, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AssetDetail`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AssetDetailProps {
    /// The asset.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The asset tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// Its picture.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Each specification.
    #[prop(default)]
    pub terms: Prop<Vec<SharedString>>,
    /// Each specification's value.
    #[prop(default)]
    pub details: Prop<Vec<SharedString>>,
    /// Rows or cells.
    #[prop(default)]
    pub variant: Prop<AssetDetailVariant>,
}

/// The looks of [`AssetDetail`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AssetDetailVariant {
    /// Rows.
    #[default]
    Rows,
    /// Cells.
    Cells,
}

/// What a [`AssetDetail`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AssetDetailEvent {
    /// 0 raise a work order, 1 see the history.
    #[args(action)]
    Action(u32),
}

/// one asset: its name and tag, its picture, its specifications, and keys to raise a work order or see its history.
#[component]
pub fn AssetDetail(props: AssetDetailProps, cx: Scope<AssetDetailEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.name).index(props.tag).variant(HeadingVariant::Title)
                )
                .child(
                    image().src(props.src).alt(props.name).fallback(copy::AD_NO_PHOTO()).ratio(1.5).variant(ImageVariant::Frame)
                )
                .child(
                    description_list().title(copy::AD_SPECS()).terms(props.terms).details(props.details)
                        .variant(Prop::bind(move || match props.variant.get() { AssetDetailVariant::Rows => DescriptionListVariant::Rows, AssetDetailVariant::Cells => DescriptionListVariant::Cells }))
                )
                .child(
                    button_group().label(copy::AD_ACTIONS()).items(split(copy::AD_ACTION_NAMES())).on_press(move |i: &u32| cx.emit(AssetDetailEvent::Action(*i)))
                )
        })
    })
}
