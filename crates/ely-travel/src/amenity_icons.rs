//! 1796 AmenityIcons: what a place has: each amenity with a glyph, lit if it has it and muted if not, in a grid or a list. (compose f117ead0)

use ely_nsh_base::{CaptionVariant, HeadingVariant, IconGlyph, IconVariant, StackVariant, TextVariant, caption, heading, icon, stack, text};
use nsh_core::prelude::*;

use crate::copy;

const SIGNS: [IconGlyph; 8] = [IconGlyph::Check, IconGlyph::Power, IconGlyph::Volume, IconGlyph::Camera, IconGlyph::Flash, IconGlyph::Settings, IconGlyph::Grid, IconGlyph::Folder];

/// The props of [`AmenityIcons`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AmenityIconsProps {
    /// The amenities.
    #[prop(default)]
    pub amenities: Prop<Vec<SharedString>>,
    /// The ones it has, by index.
    #[prop(default)]
    pub available: Prop<Vec<u32>>,
    /// A grid or a list.
    #[prop(default)]
    pub variant: Prop<AmenityIconsVariant>,
}

/// The looks of [`AmenityIcons`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AmenityIconsVariant {
    /// A grid.
    #[default]
    Grid,
    /// A list.
    List,
}

/// what a place has: each amenity with a glyph, lit if it has it and muted if not, in a grid or a list.
#[component]
pub fn AmenityIcons(props: AmenityIconsProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cells = dynamic(move || {
              let has = props.available.get();
              let columns = match props.variant.get() { AmenityIconsVariant::Grid => 3, AmenityIconsVariant::List => 1 };
              stack().variant(StackVariant::Grid).columns(columns).children(props.amenities.get().into_iter().enumerate().map(|(i, a)| {
                let on = has.contains(&(i as u32));
                stack().variant(StackVariant::Row).child(icon().glyph(SIGNS[i % SIGNS.len()]).label(Some(a.clone())).variant(if on { IconVariant::Accent } else { IconVariant::Muted })).child(text().text(a).variant(if on { TextVariant::Body } else { TextVariant::Muted })).into_element()
              }).collect::<Vec<_>>())
            });
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(copy::AM_TITLE()).variant(HeadingVariant::Section)
                )
                .child(
                    cells
                )
                .child(
                    caption().text(copy::AM_NOTE()).variant(CaptionVariant::Note)
                )
        })
    })
}
