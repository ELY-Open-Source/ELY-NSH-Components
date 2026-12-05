//! Dialog: a modal panel over a dimmed backdrop; a centered card on desktops, a sheet on phones.

use nsh_base::theme;
use nsh_core::element::{Os, os};
use nsh_core::prelude::*;

use super::tokens::{LEADING_TITLE, RADIUS_LARGE, SPACE, SPACE_SMALL, Size, TEXT_TITLE};
use crate::headless::dialog::DialogModel;

const RISE_PT: f32 = 48.0;
const LIFT_PT: f32 = 8.0;
const PULL_MAX: f32 = 4096.0;

/// The look of a [`Dialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogVariant {
    #[default]
    Default,
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Shown while true; the app owns it and hears `onClose`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title, read first by screen readers.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// The panel's width on desktops: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The content under the title.
    pub children: Prop<Children>,
}

/// The events of a [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Escape, the backdrop, the back button or a swipe down asked it to close.
    Close,
}

fn width(size: Size) -> f32 {
    match size {
        Size::Small => 320.0,
        Size::Default => 480.0,
        Size::Large => 640.0,
    }
}

/// A modal panel: it fades and rises in, and leaves the same way before it unmounts.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let model = DialogModel::new(move || props.open.get());
    let close = move || {
        if props.open.get_untracked() {
            cx.emit(DialogEvent::Close);
        }
    };
    when(model.shown, move || {
        let desktop = is_desktop();
        let rise = model
            .presence
            .interpolate(&[0.0, 1.0], &[if desktop { LIFT_PT } else { RISE_PT }, 0.0]);
        let header = text(props.title)
            .role(AccessibilityRole::Header)
            .text_size(TEXT_TITLE)
            .line_height(LEADING_TITLE)
            .font_weight(FontWeight::BOLD)
            .text_color(move || theme().foreground);
        let panel = view()
            .gap(SPACE_SMALL)
            .p(SPACE)
            .bg(move || theme().card)
            .border_1()
            .border_color(move || theme().border)
            .bind_opacity(&model.presence)
            .child(header)
            .child(props.children);
        let panel = if desktop {
            panel
                .w(move || px(width(props.size.get())))
                .max_w(percentage(1.0))
                .rounded(RADIUS_LARGE)
                .bind_translate_y(&rise)
        } else {
            let dragged = model.pull.interpolate(&[0.0, PULL_MAX], &[0.0, PULL_MAX]);
            panel
                .w_full()
                .rounded_t(RADIUS_LARGE)
                .pb_safe_area_plus(SPACE)
                .bind_translate_y(&rise.add(&dragged))
                .pan_values(None, Some(&model.pull))
                .pan_enabled(move || props.open.get())
                .on_pan_end(move |e: &PanEvent| model.release(e, close))
        };
        let backdrop = view()
            .absolute()
            .inset_0()
            .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.4))
            .bind_opacity(&model.presence)
            .focusable(false)
            .on_press(close);
        let place = move |stage: View| {
            let stage = stage.items_center();
            if desktop {
                stage.justify_center().p(SPACE)
            } else {
                stage.justify_end()
            }
        };
        if os() == Os::Android {
            // Android's modal window stalls the main thread ~14 ms per open and close (A32, A35).
            log::info!(target: "ely_nsh::dialog", "presenting on an overlay (Android)");
            return overlay()
                .inset_0()
                .on_cancel(close)
                .child(
                    place(view().absolute().inset_0())
                        .child(backdrop)
                        .child(panel),
                )
                .into_element();
        }
        nsh_base::dialog()
            .animation(ModalAnimation::None)
            .close_on_escape(false)
            .close_on_swipe(false)
            .on_cancel(close)
            .flex_1()
            .child(place(view().flex_1()).child(backdrop).child(panel))
            .into_element()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(width(size) % 4.0, 0.0);
        }
    }
}
