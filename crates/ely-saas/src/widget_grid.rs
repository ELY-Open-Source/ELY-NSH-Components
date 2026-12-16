//! 1074 WidgetGrid: a dashboard's widgets in a grid, each a panel with its figure and trace; an edit key turns on remove keys on every panel. (compose ffc44666)

use ely_nsh_base::{IconButtonVariant, IconGlyph, PanelVariant, Size, StackVariant, icon_button, panel, sparkline, stack, toggle_button};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`WidgetGrid`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct WidgetGridProps {
    /// The widgets.
    #[prop(default)]
    pub titles: Prop<Vec<SharedString>>,
    /// Each widget's current reading.
    #[prop(default)]
    pub readings: Prop<Vec<SharedString>>,
    /// Each widget's recent values.
    #[prop(default)]
    pub values: Prop<Vec<Vec<f64>>>,
    /// Ruled, ink or inset panels.
    #[prop(default)]
    pub variant: Prop<WidgetGridVariant>,
}

/// The looks of [`WidgetGrid`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum WidgetGridVariant {
    /// Ruled panels.
    #[default]
    Ruled,
    /// Ink panels.
    Ink,
    /// Inset panels.
    Inset,
}

/// What a [`WidgetGrid`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum WidgetGridEvent {
    /// Editing was turned on or off.
    #[args(on)]
    Edit(bool),
    /// A widget was removed.
    #[args(widget)]
    Remove(u32),
}

/// a dashboard's widgets in a grid, each a panel with its figure and trace; an edit key turns on remove keys on every panel.
#[component]
pub fn WidgetGrid(props: WidgetGridProps, cx: Scope<WidgetGridEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let editing = signal(false);
            let gone = signal(Vec::<u32>::new());
            let grid = dynamic(move || stack().variant(StackVariant::Grid).columns(2).children(props.titles.get().into_iter().enumerate().filter(|(i, _)| !gone.get().contains(&(*i as u32))).map(|(i, title)| panel().title(title.clone())
                .meta(props.readings.with(|r| r.get(i).cloned().unwrap_or_default()))
                .variant(match props.variant.get() { WidgetGridVariant::Ruled => PanelVariant::Ruled, WidgetGridVariant::Ink => PanelVariant::Ink, WidgetGridVariant::Inset => PanelVariant::Inset })
                .child(sparkline().label(title.clone()).values(props.values.with(|v| v.get(i).cloned().unwrap_or_default())).size(Size::Small))
                .children(editing.get().then(|| icon_button().glyph(IconGlyph::Close).label(SharedString::from(copy::WG_REMOVE().replace("{name}", &title))).variant(IconButtonVariant::Quiet).size(Size::Small)
                    .on_press(move || { gone.update(|g| g.push(i as u32)); cx.emit(WidgetGridEvent::Remove(i as u32)) }))))).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    toggle_button().label(copy::WG_EDIT()).pressed(Prop::bind(move || editing.get())).size(Size::Small).on_change(move |v: &bool| { editing.set(*v); cx.emit(WidgetGridEvent::Edit(*v)) })
                )
                .child(
                    grid
                )
        })
    })
}
