//! 1255 EditorGutter: the gutter beside code: each line's number, a mark for added, changed or deleted lines, a key to set or clear a breakpoint, and the line itself. (compose 82517136)

use ely_nsh_base::{BadgeVariant, CodeVariant, IconButtonVariant, IconGlyph, Size, StackVariant, badge, code, icon_button, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`EditorGutter`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct EditorGutterProps {
    /// The lines shown.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// The first line's number.
    #[prop(default)]
    pub start: Prop<u32>,
    /// Each line: 0 as committed, 1 added, 2 changed, 3 deleted below.
    #[prop(default)]
    pub changes: Prop<Vec<u32>>,
    /// The line numbers with breakpoints.
    #[prop(default)]
    pub breakpoints: Prop<Vec<u32>>,
    /// Ink or outline marks.
    #[prop(default)]
    pub variant: Prop<EditorGutterVariant>,
}

/// The looks of [`EditorGutter`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum EditorGutterVariant {
    /// Ink marks.
    #[default]
    Ink,
    /// Outlined marks.
    Outline,
}

/// What a [`EditorGutter`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum EditorGutterEvent {
    /// A breakpoint was set or cleared on a line.
    #[args(line)]
    Toggle(u32),
}

/// the gutter beside code: each line's number, a mark for added, changed or deleted lines, a key to set or clear a breakpoint, and the line itself.
#[component]
pub fn EditorGutter(props: EditorGutterProps, cx: Scope<EditorGutterEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let marks = signal(props.breakpoints.get_untracked());
            effect(move || marks.set(props.breakpoints.get()));
            let rows = dynamic(move || stack().variant(StackVariant::Column).children(props.lines.get().into_iter().enumerate().map(move |(i, l)| { let n = props.start.get() + i as u32; let c = props.changes.with(|x| x.get(i).copied().unwrap_or(0)).min(3); let on = marks.with(|m| m.contains(&n));
                stack().variant(StackVariant::Row)
                    .child(icon_button().glyph(if on { IconGlyph::Record } else { IconGlyph::Minus }).label(SharedString::from(copy::GU_TOGGLE().replace("{n}", &n.to_string()))).variant(IconButtonVariant::Quiet).size(Size::Small)
                        .on_press(move || { marks.update(|m| if let Some(p) = m.iter().position(|x| *x == n) { m.remove(p); } else { m.push(n) }); cx.emit(EditorGutterEvent::Toggle(n)) }))
                    .child(code().text(SharedString::from(format!("{n:>4}"))).variant(CodeVariant::Muted))
                    .child(badge().label(SharedString::from(ely_nsh_base::copy::parts(copy::GU_MARKS()).into_iter().nth(c as usize).unwrap_or_default())).size(Size::Small)
                        .variant(match props.variant.get() { EditorGutterVariant::Ink => BadgeVariant::Ink, EditorGutterVariant::Outline => BadgeVariant::Outline }))
                    .child(code().text(l).variant(CodeVariant::Ink)) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    rows
                )
        })
    })
}
