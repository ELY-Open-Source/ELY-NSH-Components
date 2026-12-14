//! 1652 OfflineMaps: map regions kept on the car, each with its size, how much has downloaded, and a key to download or update. (compose eaaaed5c)

use ely_nsh_base::{ButtonVariant, PanelVariant, ProgressBarVariant, Size, StackVariant, button, panel, progress_bar, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`OfflineMaps`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct OfflineMapsProps {
    /// The regions.
    #[prop(default)]
    pub regions: Prop<Vec<SharedString>>,
    /// Each region's size.
    #[prop(default)]
    pub sizes: Prop<Vec<SharedString>>,
    /// Each region downloaded, 0 to 100.
    #[prop(default)]
    pub done: Prop<Vec<f64>>,
    /// Fill or cell bars.
    #[prop(default)]
    pub variant: Prop<OfflineMapsVariant>,
}

/// The looks of [`OfflineMaps`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum OfflineMapsVariant {
    /// Fill bars.
    #[default]
    Fill,
    /// Cell bars.
    Cells,
}

/// What a [`OfflineMaps`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum OfflineMapsEvent {
    /// Download or update was pressed.
    #[args(region)]
    Download(u32),
}

/// map regions kept on the car, each with its size, how much has downloaded, and a key to download or update.
#[component]
pub fn OfflineMaps(props: OfflineMapsProps, cx: Scope<OfflineMapsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let rows = dynamic(move || {
              let look = match props.variant.get() { OfflineMapsVariant::Fill => ProgressBarVariant::Fill, OfflineMapsVariant::Cells => ProgressBarVariant::Cells };
              let sizes = props.sizes.get();
              stack().variant(StackVariant::Column).children(props.regions.get().into_iter().zip(props.done.get()).enumerate().map(move |(i, (r, d))| {
                stack().variant(StackVariant::Column)
                  .child(progress_bar().label(r).value(d).format(sizes.get(i).cloned().unwrap_or_default()).variant(look).size(Size::Small))
                  .child(button().label(if d >= 100.0 { copy::OM_UPDATE() } else { copy::OM_DOWNLOAD() }).size(Size::Small).variant(ButtonVariant::Quiet).on_press(move || cx.emit(OfflineMapsEvent::Download(i as u32))))
                  .into_element()
              }).collect::<Vec<_>>())
            });
            panel().title(copy::OM_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    rows
                )
        })
    })
}
