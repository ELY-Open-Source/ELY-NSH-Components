//! 2028 TemplatePicker: starting from a template: the templates as cards in a grid or masonry, a category filter, and the chosen one's preview with a use key. (compose 91068e5b)

use ely_nsh_base::{CardGridVariant, CardVariant, ImageVariant, StackVariant, card, card_grid, image, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`TemplatePicker`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct TemplatePickerProps {
    /// The templates.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each one's kind.
    #[prop(default)]
    pub kinds: Prop<Vec<SharedString>>,
    /// Each one's preview picture.
    #[prop(default)]
    pub previews: Prop<Vec<SharedString>>,
    /// A grid or masonry.
    #[prop(default)]
    pub variant: Prop<TemplatePickerVariant>,
}

/// The looks of [`TemplatePicker`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum TemplatePickerVariant {
    /// A grid.
    #[default]
    Grid,
    /// Masonry.
    Masonry,
}

/// What a [`TemplatePicker`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum TemplatePickerEvent {
    /// A template was used.
    #[args(template)]
    Use(u32),
}

/// starting from a template: the templates as cards in a grid or masonry, a category filter, and the chosen one's preview with a use key.
#[component]
pub fn TemplatePicker(props: TemplatePickerProps, cx: Scope<TemplatePickerEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let pick = signal(None::<u32>);
            let chosen = dynamic(move || match pick.get() { None => stack().variant(StackVariant::Column).into_element(), Some(i) =>
              card().title(props.names.with(|n| n.get(i as usize).cloned().unwrap_or_default())).meta(props.kinds.with(|k| k.get(i as usize).cloned().unwrap_or_default())).action(copy::TM_USE()).variant(CardVariant::Ink)
                .on_action(move || cx.emit(TemplatePickerEvent::Use(i)))
                .child(image().src(props.previews.with(|p| p.get(i as usize).cloned().unwrap_or_default())).alt(copy::TM_PREVIEW()).fallback(copy::TM_MISSING()).ratio(1.78).variant(ImageVariant::Bleed)).into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    card_grid().label(copy::TM_LABEL()).titles(props.names).meta(props.kinds)
                        .variant(Prop::bind(move || match props.variant.get() { TemplatePickerVariant::Grid => CardGridVariant::Grid, TemplatePickerVariant::Masonry => CardGridVariant::Masonry }))
                        .on_select(move |i: &u32| pick.set(Some(*i)))
                )
                .child(
                    chosen
                )
        })
    })
}
