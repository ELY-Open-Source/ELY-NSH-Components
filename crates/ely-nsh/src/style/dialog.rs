//! Dialog: a modal panel over a dimmed backdrop; a centered card on desktops, a sheet on phones; its looks are an alert, a full screen, a side drawer, a bottom sheet and a bare overlay.

use nsh_base::theme;
use nsh_core::TransformKind;
use nsh_core::element::{Os, os};
use nsh_core::prelude::*;

use super::{
    button::{ButtonVariant, button},
    icon_button::{IconButtonVariant, icon_button},
    tokens::{RADIUS_LARGE, SPACE, SPACE_SMALL, Size},
    typography::title,
};
use crate::{alias, copy, headless::dialog::DialogModel};

const RISE_PT: f32 = 48.0;
const LIFT_PT: f32 = 8.0;
const PULL_MAX: f32 = 4096.0;

/// The look of a [`Dialog`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DialogVariant {
    /// A card in the middle on desktops, a sheet on phones.
    #[default]
    Default,
    /// A question with Cancel and a confirming button; only those, Escape or the back button answer it (AlertDialog).
    Alert,
    /// The whole window, with a close button (FullscreenModal).
    Fullscreen,
    /// A full-height panel from the right edge on desktops, the whole screen on phones, with a close button (Drawer).
    Drawer,
    /// A panel from the bottom edge everywhere, with a close button (Sheet).
    Sheet,
    /// Content alone over the dimmed window, no panel; the app closes it (Overlay).
    Overlay,
}

/// The props of [`Dialog`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct DialogProps {
    /// Shown while true; the app owns it and hears `onClose`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title, read first by screen readers; an overlay only speaks it.
    #[prop(default)]
    pub title: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<DialogVariant>,
    /// The panel's width on desktops: small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// The confirming button of an alert; empty reads Confirm.
    #[prop(default)]
    pub confirm: Prop<SharedString>,
    /// The content under the title.
    pub children: Prop<Children>,
}

/// The events of a [`Dialog`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DialogEvent {
    /// Escape, the backdrop, the back button, a swipe down, Cancel or the close button asked it to close.
    Close,
    /// An alert's confirming button was pressed.
    Confirm,
}

/// Where a look puts its panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Place {
    Center,
    Bottom,
    Side,
    Fill,
}

fn place_of(variant: DialogVariant, desktop: bool) -> Place {
    match variant {
        DialogVariant::Fullscreen => Place::Fill,
        DialogVariant::Drawer if desktop => Place::Side,
        DialogVariant::Drawer => Place::Fill,
        DialogVariant::Sheet => Place::Bottom,
        DialogVariant::Overlay => Place::Center,
        DialogVariant::Default | DialogVariant::Alert if desktop => Place::Center,
        DialogVariant::Default | DialogVariant::Alert => Place::Bottom,
    }
}

fn width(size: Size) -> f32 {
    match size {
        Size::Small => 320.0,
        Size::Default => 480.0,
        Size::Large => 640.0,
    }
}

/// A modal panel: it fades and moves in, and leaves the same way before it unmounts.
#[component]
pub fn Dialog(props: DialogProps, cx: Scope<DialogEvent>) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let model = DialogModel::new(move || props.open.get());
    // Announced as it opens, including a reopen during the exit, so every look tells screen readers it arrived.
    let was_open = stored(false);
    effect(move || {
        let now = props.open.get();
        if now && !was_open.with(|w| std::mem::replace(w, now)) {
            let title = props.title.get_untracked();
            if title.is_empty() {
                log::error!("Dialog: opened with no title, so screen readers hear nothing");
            }
            announce_for_accessibility(title.to_string());
        } else {
            was_open.with(|w| *w = now);
        }
    });
    let close = move || {
        if props.open.get_untracked() {
            cx.emit(DialogEvent::Close);
        }
    };
    let closable = matches!(
        variant,
        DialogVariant::Fullscreen | DialogVariant::Drawer | DialogVariant::Sheet
    );
    let backdrop_closes = matches!(
        variant,
        DialogVariant::Default
            | DialogVariant::Fullscreen
            | DialogVariant::Drawer
            | DialogVariant::Sheet
    );
    when(model.shown, move || {
        let desktop = is_desktop();
        let place = place_of(variant, desktop);
        let header = view()
            .flex_row()
            .items_center()
            .gap(SPACE_SMALL)
            .child(
                title(props.title)
                    .role(AccessibilityRole::Header)
                    .flex_1()
                    .min_w_0(),
            )
            .child(when(
                move || closable,
                move || {
                    icon_button()
                        .variant(IconButtonVariant::Close)
                        .label(SharedString::from(copy::OVERLAY_CLOSE))
                        .on_press(close)
                },
            ));
        let answers = when(
            move || variant == DialogVariant::Alert,
            move || {
                view()
                    .flex_row()
                    .justify_end()
                    .gap(SPACE_SMALL)
                    .pt(SPACE_SMALL)
                    .child(
                        button()
                            .label(SharedString::from(copy::ALERT_CANCEL))
                            .on_press(close),
                    )
                    .child(
                        button()
                            .label(move || match props.confirm.get() {
                                c if c.is_empty() => SharedString::from(copy::ALERT_CONFIRM),
                                c => c,
                            })
                            .variant(ButtonVariant::Primary)
                            .on_press(move || cx.emit(DialogEvent::Confirm)),
                    )
            },
        );
        let panel = if variant == DialogVariant::Overlay {
            view()
                .items_center()
                .gap(SPACE_SMALL)
                .role(AccessibilityRole::Group)
                .label(props.title)
                .bind_opacity(&model.presence)
                .child(props.children)
        } else {
            view()
                .gap(SPACE_SMALL)
                .p(SPACE)
                .bg(move || theme().card)
                .border_1()
                .border_color(move || theme().border)
                .bind_opacity(&model.presence)
                // A group, so iOS keeps Cancel and Confirm reachable inside a named panel.
                .role(AccessibilityRole::Group)
                .label(props.title)
                .child(header)
                .child(
                    view()
                        .flex_col()
                        .flex_1()
                        .min_h(px(0.0))
                        .child(props.children),
                )
                .child(answers)
        };
        let panel = match place {
            Place::Center => {
                let rise = model.presence.interpolate(&[0.0, 1.0], &[LIFT_PT, 0.0]);
                let panel = panel.bind_translate_y(&rise);
                if variant == DialogVariant::Overlay {
                    panel
                } else {
                    panel
                        .w(move || px(width(props.size.get())))
                        .max_w(percentage(1.0))
                        .rounded(RADIUS_LARGE)
                }
            }
            Place::Bottom => {
                let rise = model.presence.interpolate(&[0.0, 1.0], &[RISE_PT, 0.0]);
                let dragged = model.pull.interpolate(&[0.0, PULL_MAX], &[0.0, PULL_MAX]);
                let panel = panel
                    .w_full()
                    .max_h(percentage(0.9))
                    .rounded_t(RADIUS_LARGE)
                    .pb_safe_area_plus(SPACE)
                    .bind_translate_y(&rise.add(&dragged))
                    .pan_values(None, Some(&model.pull))
                    .pan_enabled(move || variant != DialogVariant::Alert && props.open.get())
                    .on_pan_end(move |e: &PanEvent| model.release(e, close));
                if desktop {
                    panel.max_w(px(width(Size::Large)))
                } else {
                    panel
                }
            }
            Place::Side => {
                let w = width(props.size.get_untracked());
                let slide = model.presence.interpolate(&[0.0, 1.0], &[w, 0.0]);
                panel
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right_0()
                    .w(px(w))
                    .max_w(percentage(1.0))
                    .bind_transform(TransformKind::TranslateX, &slide)
            }
            Place::Fill => {
                let rise = model.presence.interpolate(&[0.0, 1.0], &[LIFT_PT, 0.0]);
                panel
                    .absolute()
                    .inset_0()
                    .pt_safe_area_plus(SPACE)
                    .pb_safe_area_plus(SPACE)
                    .bind_translate_y(&rise)
            }
        };
        let backdrop = view()
            .absolute()
            .inset_0()
            .bg(AdaptiveColor::rgb(0x000000, 0x000000).opacity(0.4))
            .bind_opacity(&model.presence)
            .focusable(false)
            .on_press(move || {
                if backdrop_closes {
                    close()
                }
            });
        let stage = move |stage: View| {
            let stage = stage.items_center();
            match place {
                Place::Center => stage.justify_center().p(SPACE),
                Place::Bottom => stage.justify_end(),
                Place::Side | Place::Fill => stage,
            }
        };
        if os() == Os::Android {
            // Android's modal window stalls the main thread ~14 ms per open and close (A32, A35).
            log::info!(target: "ely_nsh::dialog", "presenting on an overlay (Android)");
            return overlay()
                .inset_0()
                .on_cancel(close)
                .child(
                    stage(view().absolute().inset_0())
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
            .child(stage(view().flex_1()).child(backdrop).child(panel))
            .into_element()
    })
}

alias!(
    Dialog,
    DialogVariant::Alert,
    #[doc = "A question that only Cancel, the confirming button, Escape or the back button answers."]
    AlertDialog
);
alias!(
    Dialog,
    DialogVariant::Fullscreen,
    #[doc = "A modal filling the whole window, with a close button."]
    FullscreenModal
);
alias!(
    Dialog,
    DialogVariant::Drawer,
    #[doc = "A full-height panel from the right edge on desktops; the whole screen on phones."]
    Drawer
);
alias!(
    Dialog,
    DialogVariant::Sheet,
    #[doc = "A panel from the bottom edge, dragged down to close."]
    Sheet
);
alias!(
    Dialog,
    DialogVariant::Overlay,
    #[doc = "Content alone over the dimmed window; the app closes it."]
    Overlay
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_look_has_its_place() {
        assert_eq!(place_of(DialogVariant::Default, true), Place::Center);
        assert_eq!(place_of(DialogVariant::Default, false), Place::Bottom);
        assert_eq!(place_of(DialogVariant::Drawer, true), Place::Side);
        assert_eq!(place_of(DialogVariant::Drawer, false), Place::Fill);
        assert_eq!(place_of(DialogVariant::Sheet, true), Place::Bottom);
    }

    #[test]
    fn widths_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(width(size) % 4.0, 0.0);
        }
    }
}
