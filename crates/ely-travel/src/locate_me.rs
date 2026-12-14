//! 1807 LocateMe: finding the user on the map: a key to centre on them, a key to keep following, and how sure the fix is. (compose f117ead0)

use ely_nsh_base::{CaptionVariant, IconButtonVariant, IconGlyph, Size, StackVariant, ToggleButtonVariant, caption, icon_button, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`LocateMe`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct LocateMeProps {
    /// The map follows the user.
    #[prop(default)]
    pub pressed: Prop<bool>,
    /// How sure the fix is, in metres.
    #[prop(default)]
    pub accuracy: Prop<f64>,
    /// A floating or primary key.
    #[prop(default)]
    pub variant: Prop<LocateMeVariant>,
}

/// The looks of [`LocateMe`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LocateMeVariant {
    /// A floating key.
    #[default]
    Floating,
    /// A primary key.
    Primary,
}

/// What a [`LocateMe`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LocateMeEvent {
    /// Locate was pressed.
    Locate,
    /// Follow was switched.
    #[args(on)]
    Follow(bool),
}

/// finding the user on the map: a key to centre on them, a key to keep following, and how sure the fix is.
#[component]
pub fn LocateMe(props: LocateMeProps, cx: Scope<LocateMeEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    icon_button().glyph(IconGlyph::ArrowUpRight).label(copy::LM_LOCATE()).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { LocateMeVariant::Floating => IconButtonVariant::Floating, LocateMeVariant::Primary => IconButtonVariant::Primary }))
                        .on_press(move || cx.emit(LocateMeEvent::Locate))
                )
                .child(
                    toggle_button().label(copy::LM_FOLLOW()).pressed(props.pressed).variant(ToggleButtonVariant::Accent).on_change(move |v: &bool| cx.emit(LocateMeEvent::Follow(*v)))
                )
                .child(
                    caption().text(Prop::bind(move || SharedString::from(copy::LM_ACCURACY().replace("{m}", &format!("{:.0}", props.accuracy.get()))))).variant(CaptionVariant::Figure)
                )
        })
    })
}
