//! 1513 TvRemote: a TV remote: power and input, the arrow pad with OK, and back, home, volume and mute keys. (compose 7fde77d6)

use ely_nsh_base::{IconGlyph, KeyCapVariant, Size, StackVariant, key_cap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TvRemote`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TvRemoteProps {
    /// Outline or primary keys.
    #[prop(default)]
    pub variant: Prop<TvRemoteVariant>,
}

/// The looks of [`TvRemote`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TvRemoteVariant {
    /// Outline keys.
    #[default]
    Outline,
    /// Primary keys.
    Primary,
}

/// What a [`TvRemote`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TvRemoteEvent {
    /// A key was pressed, in the order of the legends.
    #[args(key)]
    Key(u32),
}

/// a TV remote: power and input, the arrow pad with OK, and back, home, volume and mute keys.
#[component]
pub fn TvRemote(props: TvRemoteProps, cx: Scope<TvRemoteEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let look = move || match props.variant.get() { TvRemoteVariant::Outline => KeyCapVariant::Outline, TvRemoteVariant::Primary => KeyCapVariant::Primary };
            let rows = dynamic(move || stack().variant(StackVariant::Column).children((0..4).map(move |r| stack().variant(StackVariant::Row).children(ely_nsh_base::copy::parts(copy::TV_KEYS()).into_iter().enumerate().skip(r * 3).take(3).map(move |(i, k)| key_cap().label(SharedString::from(k)).variant(Prop::bind(look)).size(Size::Small).on_press(move || cx.emit(TvRemoteEvent::Key(i as u32))).into_element()).collect::<Vec<_>>()).into_element()).collect::<Vec<_>>()));
            stack().variant(StackVariant::Column)
                .child(
                    key_cap().label(copy::TV_POWER()).glyph(Some(IconGlyph::Power)).variant(KeyCapVariant::Primary).on_press(move || cx.emit(TvRemoteEvent::Key(12)))
                )
                .child(
                    rows
                )
        })
    })
}
