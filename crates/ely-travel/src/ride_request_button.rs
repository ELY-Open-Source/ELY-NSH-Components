//! 1733 RideRequestButton: the key that calls a ride, with the fare on it; it shows dots while the request goes out, beside a key to cancel. (compose f117ead0)

use ely_nsh_base::{IconButtonVariant, IconGlyph, LoadingButtonVariant, Size, StackVariant, icon_button, loading_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`RideRequestButton`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct RideRequestButtonProps {
    /// The request is going out.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// The fare, as shown.
    #[prop(default)]
    pub fare: Prop<SharedString>,
    /// Primary or accent key.
    #[prop(default)]
    pub variant: Prop<RideRequestButtonVariant>,
}

/// The looks of [`RideRequestButton`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum RideRequestButtonVariant {
    /// A primary key.
    #[default]
    Primary,
    /// An accent key.
    Accent,
}

/// What a [`RideRequestButton`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum RideRequestButtonEvent {
    /// The key was pressed.
    Request,
    /// Cancel was pressed.
    Cancel,
}

/// the key that calls a ride, with the fare on it; it shows dots while the request goes out, beside a key to cancel.
#[component]
pub fn RideRequestButton(props: RideRequestButtonProps, cx: Scope<RideRequestButtonEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            stack().variant(StackVariant::Row)
                .child(
                    loading_button().label(Prop::bind(move || SharedString::from(copy::RR_REQUEST().replace("{fare}", &props.fare.get())))).loading(props.loading).size(Size::Large)
                        .variant(Prop::bind(move || match props.variant.get() { RideRequestButtonVariant::Primary => LoadingButtonVariant::Primary, RideRequestButtonVariant::Accent => LoadingButtonVariant::Accent }))
                        .on_press(move || cx.emit(RideRequestButtonEvent::Request))
                )
                .child(
                    icon_button().glyph(IconGlyph::Close).label(copy::RR_CANCEL()).variant(IconButtonVariant::Quiet).size(Size::Large).on_press(move || cx.emit(RideRequestButtonEvent::Cancel))
                )
        })
    })
}
