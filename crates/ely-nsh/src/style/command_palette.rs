//! CommandPalette: NSH's command search in the library's dialog; Spotlight sets the query in large type.

use nsh_core::prelude::*;

use super::{
    adapt::touch_height,
    dialog::dialog,
    tokens::{FONT_SANS, Size, WEIGHT_BODY},
    typography::body,
};
use crate::{alias, copy};

/// One command of a [`CommandPalette`].
#[derive(Debug, Clone, Default, PartialEq, JsObject)]
pub struct PaletteItem {
    /// What a choice reports.
    pub id: SharedString,
    /// What its row shows, screen readers say and the query matches.
    pub label: SharedString,
    /// Its section; adjacent items of one group show under one heading. Empty: none.
    pub group: SharedString,
}

/// The look of a [`CommandPalette`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CommandPaletteVariant {
    /// A field over the commands, in body type.
    #[default]
    Default,
    /// The query in large type over the matches.
    Spotlight,
}

/// The props of [`CommandPalette`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct CommandPaletteProps {
    /// Shown while true; the app owns it and hears `onClose`.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The title, and what screen readers call the list.
    #[prop(default)]
    pub label: Prop<SharedString>,
    /// The commands, in order.
    #[prop(default)]
    pub items: Prop<Vec<PaletteItem>>,
    /// The look; read when it is made.
    #[prop(default)]
    pub variant: Prop<CommandPaletteVariant>,
    /// Small, default or large.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The events of [`CommandPalette`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CommandPaletteEvent {
    /// A command was chosen: its `id`.
    Select(SharedString),
    /// Escape on an empty query, the backdrop or back asked it to close.
    Close,
}

/// The query's type size per look.
fn query_size(variant: CommandPaletteVariant) -> f32 {
    match variant {
        CommandPaletteVariant::Default => 16.0,
        CommandPaletteVariant::Spotlight => 24.0,
    }
}

/// A dialog holding a search over the commands: Up and Down move the highlight, Return chooses, Escape clears and then closes.
#[component]
pub fn CommandPalette(
    props: CommandPaletteProps,
    cx: Scope<CommandPaletteEvent>,
) -> impl IntoElement {
    let variant = props.variant.get_untracked();
    let placeholder = match variant {
        CommandPaletteVariant::Default => copy::COMMAND_PLACEHOLDER,
        CommandPaletteVariant::Spotlight => copy::SPOTLIGHT_PLACEHOLDER,
    };
    let items = move || {
        props
            .items
            .get()
            .into_iter()
            .map(|i| {
                let item = nsh_base::CommandItem::new(i.id, i.label);
                if i.group.is_empty() {
                    item
                } else {
                    item.group(i.group)
                }
            })
            .collect::<Vec<_>>()
    };
    dialog()
        .open(props.open)
        .title(props.label)
        .size(move || {
            if variant == CommandPaletteVariant::Spotlight {
                Size::Large
            } else {
                props.size.get()
            }
        })
        .on_close(move || cx.emit(CommandPaletteEvent::Close))
        .child(
            nsh_base::command()
                .items(items)
                .placeholder(Some(SharedString::from(placeholder)))
                .auto_focus(true)
                .accessibility_label(move || Some(props.label.get()))
                .search_bar_class(Some(SharedString::from("flex-row items-center border-b border-border pb-3")))
                .search_class(Some(SharedString::from("flex-1 text-foreground")))
                .search_style(move |s| {
                    s.font_family(FONT_SANS.family)
                        .text_size(px(query_size(variant)))
                        .min_h(px(touch_height(0.0)))
                })
                .list_class(Some(SharedString::from("max-h-[360px] pt-3")))
                .item_class(Some(SharedString::from(
                    "h-11 px-3 rounded-sm justify-center text-foreground focus:bg-muted hover:bg-muted disabled:opacity-40",
                )))
                .group_class(Some(SharedString::from(
                    "px-3 pt-4 pb-1 text-xs uppercase tracking-widest text-muted-foreground",
                )))
                .separator(false)
                .empty(
                    body(SharedString::from(copy::COMMAND_EMPTY))
                        .px(px(12.0))
                        .py(px(12.0))
                        .font_weight(WEIGHT_BODY),
                )
                .on_select(move |id: &SharedString| cx.emit(CommandPaletteEvent::Select(id.clone())))
                .on_cancel(move || cx.emit(CommandPaletteEvent::Close)),
        )
}

alias!(
    CommandPalette,
    CommandPaletteVariant::Spotlight,
    #[doc = "A search over commands with the query in large type."]
    Spotlight
);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spotlight_sets_the_query_larger() {
        assert!(
            query_size(CommandPaletteVariant::Spotlight)
                > query_size(CommandPaletteVariant::Default)
        );
        assert_eq!(query_size(CommandPaletteVariant::Default) % 4.0, 0.0);
        assert_eq!(query_size(CommandPaletteVariant::Spotlight) % 4.0, 0.0);
    }
}
