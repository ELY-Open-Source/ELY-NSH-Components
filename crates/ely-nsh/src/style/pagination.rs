//! Pagination: page numbers between Previous and Next on desktop; Previous, the page in words and Next on phones.

use nsh_base::{PaginationItemKind, PaginationItemState, theme};
use nsh_core::{element::is_desktop, prelude::*};

use super::{
    adapt::touch_height,
    glyph::{Glyph, paint},
    resolve,
    tokens::{FONT_MONO, Size, WEIGHT_VALUE},
};
use crate::copy;

/// The props of [`Pagination`].
#[derive(Debug, Clone, PartialEq, Props)]
pub struct PaginationProps {
    /// The current page, from 1.
    #[prop(default = 1)]
    pub page: Prop<u32>,
    /// How many pages there are.
    #[prop(default = 1)]
    pub total: Prop<u32>,
    /// Small, default or large items.
    #[prop(default)]
    pub size: Prop<Size>,
    /// No item takes a press.
    #[prop(default)]
    pub disabled: Prop<bool>,
}

/// The events of a [`Pagination`].
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PaginationEvent {
    /// The user picked another page.
    #[args(page)]
    Change(u32),
}

/// Side of a square item, and its number size.
fn metrics(size: Size) -> (f32, f32) {
    match size {
        Size::Small => (32.0, 12.0),
        Size::Default => (40.0, 14.0),
        Size::Large => (48.0, 16.0),
    }
}

/// The page NSH holds current: `page` kept inside `1..=max(total, 1)`.
pub(crate) fn shown_page(page: u32, total: u32) -> u32 {
    page.clamp(1, total.max(1))
}

/// The page shown in words on a phone.
pub(crate) fn page_of(page: u32) -> String {
    copy::NAV_PAGE.replace("{n}", &page.to_string())
}

/// What an item shows: a chevron for Previous and Next, the number in mono, an ellipsis for a gap.
fn item(state: &PaginationItemState, number: f32) -> AnyElement {
    let ink = if state.current {
        theme().primary_foreground
    } else {
        theme().foreground
    };
    let numeral = |words: SharedString| {
        text(words)
            .font_family(FONT_MONO.family)
            .font_weight(WEIGHT_VALUE)
            .text_size(px(number))
            .text_color(ink)
            .into_element()
    };
    match state.kind {
        PaginationItemKind::Previous | PaginationItemKind::Next => {
            let glyph = if state.kind == PaginationItemKind::Previous {
                Glyph::ChevronLeft
            } else {
                Glyph::ChevronRight
            };
            canvas(move || paint(glyph, 16.0, resolve(theme().foreground)))
                .size(px(16.0))
                .into_element()
        }
        PaginationItemKind::Ellipsis => numeral("…".into()),
        _ => numeral(state.page.to_string().into()),
    }
}

/// NSH's pagination owns the pages shown, the presses, the keyboard and the current-page state; this draws its items.
#[component]
pub fn Pagination(props: PaginationProps, cx: Scope<PaginationEvent>) -> impl IntoElement {
    let compact = !is_desktop();
    let metric = move || metrics(props.size.get());
    let side = move || touch_height(metric().0);
    let pager = nsh_base::pagination()
        .page(props.page)
        .total_pages(props.total)
        .compact(compact)
        .disabled(props.disabled)
        .accessibility_label(Some(SharedString::from(copy::NAV_PAGINATION)))
        .previous_accessibility_label(Some(SharedString::from(copy::NAV_PREVIOUS_PAGE)))
        .next_accessibility_label(Some(SharedString::from(copy::NAV_NEXT_PAGE)))
        .item_class(Some(SharedString::from(
            "flex-row items-center justify-center rounded-[2px] border border-transparent \
             transition-colors duration-120 hover:border-border \
             selected:bg-primary selected:border-primary disabled:opacity-40 \
             focus:outline focus:outline-ring focus:outline-offset-2",
        )))
        .item_style(move |s| s.w(move || px(side())).h(move || px(side())))
        .render_item(move |state: &PaginationItemState| item(state, metric().1))
        .on_change(move |page: &u32| cx.emit(PaginationEvent::Change(*page)))
        .flex_row()
        .items_center()
        .gap(px(4.0));
    if !compact {
        return pager.into_element();
    }
    pager
        .child(
            text(move || {
                SharedString::from(page_of(shown_page(props.page.get(), props.total.get())))
            })
            .font_family(FONT_MONO.family)
            .font_weight(WEIGHT_VALUE)
            .text_size(move || px(metric().1))
            .text_color(move || theme().foreground)
            .px(px(12.0)),
        )
        .into_element()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_readout_shows_the_page_nsh_holds() {
        assert_eq!(
            [shown_page(9, 3), shown_page(0, 3), shown_page(2, 0)],
            [3, 1, 1]
        );
    }

    #[test]
    fn items_sit_on_the_grid() {
        for size in [Size::Small, Size::Default, Size::Large] {
            assert_eq!(metrics(size).0 % 4.0, 0.0, "{size:?}");
        }
    }
}
