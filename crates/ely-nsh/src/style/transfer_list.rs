//! TransferList: items moved between an available column and a chosen column.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_target,
    chip_select::flip,
    glyph::Glyph,
    icon_button::icon_button,
    tokens::{FONT_SANS, LINE, SPACE_SMALL, Size, WEIGHT_BODY, focus_ring},
    typography::label,
};
use crate::{copy, headless::motion::QUICK_MS};

/// The look of a [`TransferList`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TransferListVariant {
    /// Two hairline columns side by side, the moves between them.
    #[default]
    Default,
    /// The columns stacked, the moves between them; for narrow spaces.
    Stacked,
}

/// The props of [`TransferList`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct TransferListProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// Every item, in order; each is its own value.
    #[prop(default)]
    pub options: Prop<Vec<SharedString>>,
    /// The chosen items, in the options' order; the app owns them and hears `onChange`.
    #[prop(default)]
    pub value: Prop<Vec<SharedString>>,
    /// The look, read when it is made; phones always stack.
    #[prop(default)]
    pub variant: Prop<TransferListVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No moving; dimmed.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`TransferList`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TransferListEvent {
    /// The chosen items as they would be, in the options' order.
    Change(Vec<SharedString>),
}

/// The chosen set after moving `picked` in (`add`) or out, kept in the options' order.
pub(crate) fn moved(
    options: &[SharedString],
    chosen: &[SharedString],
    picked: &[SharedString],
    add: bool,
) -> Vec<SharedString> {
    options
        .iter()
        .filter(|o| {
            if picked.contains(o) {
                add
            } else {
                chosen.contains(o)
            }
        })
        .cloned()
        .collect()
}

/// Row height and text size per step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (28.0, 12.0),
        Size::Default => (36.0, 14.0),
        Size::Large => (44.0, 16.0),
    }
}

/// Each column is one Tab stop of latching rows (NSH's toggle group); the moves carry the latched rows across.
#[component]
pub fn TransferList(props: TransferListProps, cx: Scope<TransferListEvent>) -> impl IntoElement {
    let picked = signal(Vec::<SharedString>::new());
    let stacked = props.variant.get_untracked() == TransferListVariant::Stacked || !is_desktop();
    let metric = move || metrics(props.size.get());
    let row = move |item: ReadSignal<SharedString>, _: ReadSignal<usize>| {
        let on = move || picked.get().contains(&item.get());
        let face = nsh_base::toggle()
            .pressed(on)
            .disabled(props.disabled)
            .accessibility_label(move || Some(item.get()))
            .on_change(move |_: &bool| {
                let next = flip(
                    &props.options.get_untracked(),
                    &picked.get_untracked(),
                    &item.get_untracked(),
                );
                picked.set(next);
            })
            .flex_row()
            .items_center()
            .h(move || px(metric().0))
            .px(px(12.0))
            .bg(move || {
                if on() {
                    theme().muted
                } else {
                    AdaptiveColor::TRANSPARENT
                }
            })
            .transition_colors()
            .duration(QUICK_MS)
            .hover(|s| s.bg(move || theme().muted))
            .focus(focus_ring)
            .child(
                text(move || item.get())
                    .font_family(FONT_SANS.family)
                    .font_weight(WEIGHT_BODY)
                    .text_size(move || px(metric().1))
                    .text_color(move || {
                        if on() {
                            theme().foreground
                        } else {
                            theme().muted_foreground
                        }
                    }),
            );
        touch_target(face)
    };
    let column = move |chosen: bool| {
        let items = move || {
            let value = props.value.get();
            props
                .options
                .get()
                .into_iter()
                .filter(|o| value.contains(o) == chosen)
                .collect::<Vec<_>>()
        };
        nsh_base::toggle_group()
            .disabled(props.disabled)
            .flex_col()
            .flex_1()
            .min_w(px(160.0))
            .min_h(move || px(metric().0 * 4.0))
            .border(LINE)
            .border_color(move || theme().border)
            .rounded(px(4.0))
            .py(px(4.0))
            .child(each(items, |o| o.clone(), row))
    };
    let shift = move |add: bool| {
        let next = moved(
            &props.options.get_untracked(),
            &props.value.get_untracked(),
            &picked.get_untracked(),
            add,
        );
        picked.set(Vec::new());
        cx.emit(TransferListEvent::Change(next));
    };
    let moves = view()
        .flex_col()
        .justify_center()
        .gap(SPACE_SMALL)
        .child(
            icon_button()
                .glyph(Glyph::Plus)
                .label(SharedString::from(copy::TRANSFER_ADD))
                .disabled(props.disabled)
                .on_press(move || shift(true)),
        )
        .child(
            icon_button()
                .glyph(Glyph::Minus)
                .label(SharedString::from(copy::TRANSFER_REMOVE))
                .disabled(props.disabled)
                .on_press(move || shift(false)),
        );
    let body = view()
        .gap(px(12.0))
        .child(column(false))
        .child(moves)
        .child(column(true));
    let body = if stacked {
        body.flex_col()
    } else {
        body.flex_row()
    };
    view()
        .flex_col()
        .gap(SPACE_SMALL)
        .role(AccessibilityRole::Group)
        .label(props.label)
        .opacity(move || if props.disabled.get() { 0.4_f32 } else { 1.0 })
        .child(label(props.label))
        .child(body)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_keep_the_options_order() {
        let options: Vec<SharedString> = ["Kick", "Snare", "Bass"].map(Into::into).to_vec();
        let chosen: Vec<SharedString> = vec!["Bass".into()];
        assert_eq!(
            moved(&options, &chosen, &["Kick".into()], true),
            ["Kick", "Bass"]
        );
        assert!(moved(&options, &chosen, &["Bass".into()], false).is_empty());
    }
}
