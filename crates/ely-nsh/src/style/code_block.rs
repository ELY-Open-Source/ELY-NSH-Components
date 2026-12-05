//! CodeBlock: lines of code in one ink, a gutter of line numbers, and a copy action shown by intent.

use nsh_base::theme;
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    copy_button::copy_button,
    tokens::{FONT_MONO, LINE, RADIUS, SPACE, SPACE_SMALL, Size, WEIGHT_VALUE},
};
use crate::{
    copy,
    headless::intent::{region, secondary},
};

/// The look of a [`CodeBlock`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CodeBlockVariant {
    /// A gutter of line numbers before the code.
    #[default]
    Numbered,
    /// The code alone.
    Plain,
}

/// The props of [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CodeBlockProps {
    /// The code; `\n` ends a line.
    #[prop(default)]
    pub code: Prop<SharedString>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<CodeBlockVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of a [`CodeBlock`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CodeBlockEvent {
    /// The code went to the clipboard.
    Copy,
}

/// Text size and line height, both on the 4pt grid for the line height.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (12.0, 20.0),
        Size::Default => (13.0, 20.0),
        Size::Large => (14.0, 24.0),
    }
}

/// The lines of the code; a trailing newline adds no empty line.
fn lines(code: &str) -> Vec<SharedString> {
    code.strip_suffix('\n')
        .unwrap_or(code)
        .split('\n')
        .map(|l| SharedString::from(l.trim_end_matches('\r').to_owned()))
        .collect()
}

/// The gutter's width in digits: as many as the last line number has.
fn gutter_digits(count: usize) -> usize {
    count.max(1).to_string().len()
}

/// One line of monospace text that never wraps; the block scrolls sideways instead.
fn mono(
    content: impl IntoReactive<SharedString>,
    size: impl Fn() -> (f32, f32) + Copy + 'static,
) -> Text {
    text(content)
        .font_family(FONT_MONO.family)
        .font_weight(WEIGHT_VALUE)
        .tabular_nums()
        .number_of_lines(1u32)
        .text_size(move || px(size().0))
        .line_height(move || px(size().1))
}

/// The code reads as one text; on desktops the copy action shows on hover, focus or a press, on touch devices it stays shown.
#[component]
pub fn CodeBlock(props: CodeBlockProps, cx: Scope<CodeBlockEvent>) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let all = computed(move || lines(&props.code.get()));
    let numbered = props.variant.get_untracked() == CodeBlockVariant::Numbered;
    let line = move |content: ReadSignal<SharedString>, index: ReadSignal<usize>| {
        let number = view()
            .min_w(move || px(metric().0 * 0.6 * gutter_digits(all.get().len()) as f32))
            .items_end()
            .flex_shrink_0()
            .child(
                mono(
                    move || SharedString::from((index.get() + 1).to_string()),
                    metric,
                )
                .text_color(move || theme().muted_foreground),
            );
        view()
            .flex_row()
            .gap(SPACE)
            .children(numbered.then_some(number))
            .child(
                mono(move || content.get(), metric)
                    .flex_shrink_0()
                    .text_color(move || theme().foreground),
            )
    };
    let body = scroll().horizontal().scrollbar(false).flex_1().child(
        view()
            .flex_col()
            .py(SPACE_SMALL)
            .px(SPACE)
            .role(AccessibilityRole::Text)
            .label(props.code)
            .child(each(move || all.get(), |l| l.clone(), line)),
    );
    let copy = secondary(
        view().p(px(4.0)).child(
            copy_button()
                .value(props.code)
                .label(SharedString::from(copy::CODE_COPY))
                .size(Size::Small)
                .on_copy(move |_: &SharedString| cx.emit(CodeBlockEvent::Copy)),
        ),
        !is_desktop(),
    );
    region(
        view()
            .flex_row()
            .items_start()
            .rounded(RADIUS)
            .border(LINE)
            .border_color(move || theme().border)
            .child(body)
            .child(copy),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_splits_into_lines_without_a_trailing_empty_one() {
        assert_eq!(lines("a\nb\n"), ["a", "b"]);
        assert_eq!(lines("a\r\nb"), ["a", "b"]);
        assert_eq!(lines(""), [""]);
    }

    #[test]
    fn the_gutter_fits_the_last_line_number() {
        assert_eq!(gutter_digits(9), 1);
        assert_eq!(gutter_digits(10), 2);
        assert_eq!(gutter_digits(0), 1);
    }
}
