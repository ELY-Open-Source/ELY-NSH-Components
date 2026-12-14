//! 0730 PackStation: a packing bench: the order's items ticked into the box, the box size suggested on a segment, the scale's weight on a lit readout and the label printed. (compose ad5a89da)

use ely_nsh_base::{CheckboxGroupVariant, LcdReadoutVariant, LoadingButtonVariant, PanelVariant, checkbox_group, lcd_readout, loading_button, panel, segmented_control};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`PackStation`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct PackStationProps {
    /// The items to pack.
    #[prop(default)]
    pub items: Prop<Vec<SharedString>>,
    /// The box size suggested.
    #[prop(default)]
    pub suggested: Prop<u32>,
    /// The scale's reading in kilograms.
    #[prop(default)]
    pub weight: Prop<f64>,
    /// The label is printing.
    #[prop(default)]
    pub loading: Prop<bool>,
    /// A backlit or reflective readout.
    #[prop(default)]
    pub variant: Prop<PackStationVariant>,
}

/// The looks of [`PackStation`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum PackStationVariant {
    /// A backlit readout.
    #[default]
    Backlit,
    /// A reflective readout.
    Reflective,
}

/// What a [`PackStation`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum PackStationEvent {
    /// The label was printed for a box size.
    #[args(size)]
    Print(u32),
}

/// a packing bench: the order's items ticked into the box, the box size suggested on a segment, the scale's weight on a lit readout and the label printed.
#[component]
pub fn PackStation(props: PackStationProps, cx: Scope<PackStationEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let size = signal(0u32);
            effect(move || size.set(props.suggested.get()));
            let packed = signal(Vec::<SharedString>::new());
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(copy::PK_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    checkbox_group().label(copy::PK_ITEMS()).items(props.items).value(Prop::bind(move || packed.get())).variant(CheckboxGroupVariant::List)
                        .on_change(move |v: &Vec<String>| packed.set(v.iter().map(|s| SharedString::from(s.clone())).collect()))
                )
                .child(
                    segmented_control().label(copy::PK_BOX()).items(split(copy::PK_BOXES())).value(Prop::bind(move || size.get())).on_change(move |i: &u32| size.set(*i))
                )
                .child(
                    lcd_readout().label(copy::PK_SCALE()).lines(Prop::bind(move || vec![SharedString::from(copy::PK_WEIGHT().replace("{kg}", &format!("{:.2}", props.weight.get())))])).labels(split(copy::PK_LIGHT()))
                        .variant(Prop::bind(move || match props.variant.get() { PackStationVariant::Backlit => LcdReadoutVariant::Backlit, PackStationVariant::Reflective => LcdReadoutVariant::Reflective }))
                )
                .child(
                    loading_button().label(copy::PK_PRINT()).loading(props.loading).variant(LoadingButtonVariant::Primary)
                        .on_press(move || cx.emit(PackStationEvent::Print(size.get())))
                )
        })
    })
}
