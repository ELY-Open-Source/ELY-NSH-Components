//! LogViewer: log lines in monospace columns, time, level and message; only lines in view exist, and it follows the newest line. The Terminal look (TerminalView) shows messages only, under a command line.

use nsh_base::theme;
use nsh_core::{element::input, prelude::*};

use super::{
    adapt::touch_height,
    button::{ButtonVariant, button},
    resolve,
    tokens::{
        FONT_MONO, LINE, RADIUS, SPACE, SPACE_SMALL, Size, WEIGHT_LABEL, WEIGHT_VALUE, focus_inset,
    },
    typography::label,
};
use crate::{alias, copy};

/// How serious a [`LogLine`] is.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LogLevel {
    /// Detail for debugging, dimmed.
    Debug,
    /// Normal operation.
    #[default]
    Info,
    /// Something to look at, in the full foreground.
    Warn,
    /// A failure, its level in the accent.
    Error,
}

/// One line of a [`LogViewer`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct LogLine {
    /// When, as the app formats it.
    pub time: SharedString,
    /// How serious.
    pub level: LogLevel,
    /// What happened.
    pub message: SharedString,
}

/// The look of a [`LogViewer`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum LogViewerVariant {
    /// Time, level and message.
    #[default]
    Default,
    /// Level and message, for narrow places.
    Compact,
    /// Messages only, with a command line under them (TerminalView).
    Terminal,
}

/// The events of a [`LogViewer`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum LogViewerEvent {
    /// Return on the Terminal look's command line: the command typed; the line then empties.
    Command(SharedString),
}

/// The props of [`LogViewer`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct LogViewerProps {
    /// The name above it, uppercased; also what screen readers call it.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The lines, oldest first; new ones go at the end.
    #[prop(default)]
    pub lines: Prop<Vec<LogLine>>,
    /// The look.
    #[prop(default)]
    pub variant: Prop<LogViewerVariant>,
    /// Small, default or large text.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The three-letter code of a level.
fn code(level: LogLevel) -> &'static str {
    match level {
        LogLevel::Debug => copy::LOG_DEBUG,
        LogLevel::Info => copy::LOG_INFO,
        LogLevel::Warn => copy::LOG_WARN,
        LogLevel::Error => copy::LOG_ERROR,
    }
}

/// Text size and row height per step.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (11.0, 20.0),
        Size::Default => (12.0, 24.0),
        Size::Large => (14.0, 28.0),
    }
}

/// How near the end, in points, still counts as following it.
const FOLLOW: f32 = 48.0;

/// One monospace column cell.
fn mono(content: impl IntoReactive<SharedString>, size: impl Fn() -> f32 + Copy + 'static) -> Text {
    text(content)
        .font_family(FONT_MONO.family)
        .tabular_nums()
        .number_of_lines(1u32)
        .text_size(move || px(size()))
}

/// Recycled rows of NSH's virtual list that stay at the newest line; scrolled away from it, a button brings it back. The list is a named region and, with lines, a Tab stop the keyboard scrolls.
#[component]
pub fn LogViewer(props: LogViewerProps, cx: Scope<LogViewerEvent>) -> impl IntoElement {
    let metric = move || metrics(props.size.get());
    let count = move || props.lines.with(|l| l.len());
    let last_seen = signal(None::<usize>);
    let behind = move || {
        let n = count();
        n > 0 && last_seen.get().is_some_and(|last| last + 1 < n)
    };
    let list = element_ref();
    let look = props.variant.get_untracked();
    let compact = look != LogViewerVariant::Default;
    let terminal = look == LogViewerVariant::Terminal;
    let row = move |at: Position| {
        let line = move || {
            props
                .lines
                .with(|l| l.get(at.index()).cloned().unwrap_or_default())
        };
        let level = move || line().level;
        let time = (!compact).then(|| {
            mono(move || line().time, move || metric().0)
                .flex_shrink_0()
                .font_weight(WEIGHT_VALUE)
                .text_color(move || theme().muted_foreground)
        });
        view()
            .flex_row()
            .items_center()
            .gap(SPACE)
            .h(move || px(metric().1))
            .px(SPACE)
            .role(AccessibilityRole::Text)
            .label(move || {
                let l = line();
                if terminal {
                    l.message
                } else {
                    SharedString::from(format!("{} {} {}", l.time, code(l.level), l.message))
                }
            })
            .children(time)
            .children((!terminal).then(|| {
                mono(move || code(level()), move || metric().0)
                    .uppercase()
                    .w(px(32.0))
                    .flex_shrink_0()
                    .font_weight(WEIGHT_LABEL)
                    .text_color(move || match level() {
                        LogLevel::Error => theme().primary,
                        LogLevel::Warn => theme().foreground,
                        _ => theme().muted_foreground,
                    })
            }))
            .child(
                mono(move || line().message, move || metric().0)
                    .flex_1()
                    .font_weight(WEIGHT_VALUE)
                    .text_color(move || {
                        if level() == LogLevel::Debug {
                            theme().muted_foreground
                        } else {
                            theme().foreground
                        }
                    }),
            )
    };
    let rows = virtual_list(count, row)
        .element_ref(&list)
        .flex_1()
        .min_h(px(160.0))
        .content_padding_y(SPACE_SMALL)
        .estimated_item_size(px(metrics(props.size.get_untracked()).1))
        .follow_end(px(FOLLOW))
        .initial_scroll_index(count().saturating_sub(1))
        .role(AccessibilityRole::Region)
        .label(props.label)
        .focusable(move || count() > 0)
        .focus(|s| focus_inset(s, theme().ring))
        .on_viewable_items_change(move |v: &ViewableItems| {
            last_seen.set(v.viewable.map(|(_, last)| last))
        });
    let before = signal(count());
    effect(move || {
        let now = count();
        if before.get_untracked() == 0 && now > 0 {
            list.scroll_to_end(false);
        }
        before.set(now);
    });
    let latest = when(behind, move || {
        view()
            .absolute()
            .right(SPACE_SMALL)
            .bottom(SPACE_SMALL)
            .child(
                button()
                    .label(SharedString::from(copy::LOG_LATEST))
                    .variant(ButtonVariant::Default)
                    .size(Size::Small)
                    .on_press(move || list.scroll_to_end(false)),
            )
    });
    view()
        .flex_col()
        .flex_1()
        .min_h(px(0.0))
        .gap(SPACE_SMALL)
        .child(label(props.label).accessibility_elements_hidden(true))
        .child(
            view()
                .flex_col()
                .flex_1()
                .min_h(px(0.0))
                .rounded(RADIUS)
                .border(LINE)
                .border_color(move || theme().border)
                .child(rows)
                .child(latest)
                .children(terminal.then(|| prompt(props.size, cx))),
        )
}

/// The command line: a `$` then a monospace input; Return sends the command and empties it.
fn prompt(size: Prop<Size>, cx: Scope<LogViewerEvent>) -> View {
    let draft = signal(String::new());
    let metric = move || metrics(size.get());
    view()
        .flex_row()
        .items_center()
        .gap(SPACE_SMALL)
        .px(SPACE)
        .h(move || px(touch_height(metric().1 + 8.0)))
        .child(
            mono("$", move || metric().0)
                .font_weight(WEIGHT_LABEL)
                .text_color(move || theme().muted_foreground),
        )
        .child(
            input()
                .flex_1()
                .min_w_0()
                .self_stretch()
                .value(move || draft.get())
                .optional_label(move || Some(SharedString::from(copy::TERMINAL_INPUT)))
                .caret_color(move || resolve(theme().primary))
                .auto_correct(false)
                .auto_capitalize(AutoCapitalize::None)
                .font_family(FONT_MONO.family)
                .font_weight(WEIGHT_VALUE)
                .text_size(move || px(metric().0))
                .text_color(move || theme().foreground)
                .on_change(move |t: &str| draft.set(t.to_owned()))
                .on_submit(move |t: &str| {
                    log::info!("terminal command: {t}");
                    cx.emit(LogViewerEvent::Command(t.to_owned().into()));
                    draft.set(String::new());
                }),
        )
}

alias!(
    LogViewer,
    LogViewerVariant::Terminal,
    #[doc = "A terminal: monospace output over a command line."]
    TerminalView
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_level_has_a_three_letter_code() {
        for level in [
            LogLevel::Debug,
            LogLevel::Info,
            LogLevel::Warn,
            LogLevel::Error,
        ] {
            assert_eq!(code(level).chars().count(), 3);
        }
    }
}
