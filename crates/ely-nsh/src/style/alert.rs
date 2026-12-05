//! Alert: an inline notice, an LED beside its title and message; its dismiss shows on intent.

use nsh_base::theme;
use nsh_core::prelude::*;

use super::{
    icon_button::{IconButtonVariant, icon_button},
    tokens::{LINE, RADIUS, SPACE_SMALL, Size},
    typography::{body, title},
};
use crate::{
    copy,
    headless::intent::{region, secondary},
};

/// The look of an [`Alert`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AlertVariant {
    /// An unlit LED: something to know.
    #[default]
    Default,
    /// An LED lit in the accent: something to act on.
    Accent,
}

/// The props of [`Alert`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct AlertProps {
    /// The notice, bold.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// Its detail, light.
    #[prop(default)]
    pub message: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<AlertVariant>,
}

/// The events of an [`Alert`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AlertEvent {
    /// The dismiss was pressed: remove the alert.
    Dismiss,
}

/// What screen readers read as it shows.
fn spoken(title: &str, message: &str) -> String {
    if message.is_empty() {
        title.to_owned()
    } else {
        format!("{title}, {message}")
    }
}

/// Screen readers announce it as it mounts; its dismiss stays hidden until hover, focus, a press or touch.
#[component]
pub fn Alert(props: AlertProps, cx: Scope<AlertEvent>) -> impl IntoElement {
    announce_for_accessibility(spoken(
        &props.title.get_untracked(),
        &props.message.get_untracked(),
    ));
    let lit = move || props.variant.get() == AlertVariant::Accent;
    region(
        view()
            .flex_row()
            .items_start()
            .gap(SPACE_SMALL)
            .py(SPACE_SMALL)
            .role(AccessibilityRole::Alert)
            .label(move || SharedString::from(spoken(&props.title.get(), &props.message.get())))
            .child(
                view()
                    .flex_none()
                    .mt(px(8.0))
                    .w(px(8.0))
                    .h(px(8.0))
                    .rounded(RADIUS)
                    .border(LINE)
                    .border_color(move || theme().foreground)
                    .bg(move || {
                        if lit() {
                            theme().primary
                        } else {
                            theme().background
                        }
                    }),
            )
            .child(
                view()
                    .flex_col()
                    .flex_1()
                    .gap(px(4.0))
                    .child(title(props.title))
                    .child(body(props.message)),
            )
            .child(secondary(
                icon_button()
                    .variant(IconButtonVariant::Close)
                    .label(SharedString::from(copy::DISMISS))
                    .size(Size::Small)
                    .on_press(move || cx.emit(AlertEvent::Dismiss)),
                false,
            )),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn screen_readers_hear_the_title_then_the_message() {
        assert_eq!(spoken("Disk full", ""), "Disk full");
        assert_eq!(spoken("Disk full", "Free 2 GB"), "Disk full, Free 2 GB");
    }
}
