//! 0489 QuickActionsGrid: the everyday actions as a grid of glyph keys: transfer, pay, request, top up, cards and statements. (compose 4b766c6f)

use ely_nsh_base::{IconGlyph, KeyCapVariant, Size, StackVariant, key_cap, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`QuickActionsGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct QuickActionsGridProps {
    /// Outlined or solid keys.
    #[prop(default)]
    pub variant: Prop<QuickActionsGridVariant>,
    /// The keys' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`QuickActionsGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum QuickActionsGridVariant {
    /// Outlined keys.
    #[default]
    Outline,
    /// Solid keys.
    Solid,
}

/// What a [`QuickActionsGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum QuickActionsGridEvent {
    /// An action was pressed.
    #[args(index)]
    Use(u32),
}

/// the everyday actions as a grid of glyph keys: transfer, pay, request, top up, cards and statements.
#[component]
pub fn QuickActionsGrid(props: QuickActionsGridProps, cx: Scope<QuickActionsGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let glyphs = [IconGlyph::ArrowRight, IconGlyph::ArrowUpRight, IconGlyph::Download, IconGlyph::Plus, IconGlyph::Grid, IconGlyph::File];
            let keys = ely_nsh_base::copy::parts(copy::QA_ACTIONS()).into_iter().zip(glyphs).enumerate().map(move |(i, (name, glyph))| key_cap().label(name).glyph(Some(glyph)).size(props.size)
                .variant(Prop::bind(move || match props.variant.get() { QuickActionsGridVariant::Outline => KeyCapVariant::Outline, QuickActionsGridVariant::Solid => KeyCapVariant::Primary }))
                .on_press(move || cx.emit(QuickActionsGridEvent::Use(i as u32))));
            stack().variant(StackVariant::Grid).columns(3)
                .children(keys)
        })
    })
}
