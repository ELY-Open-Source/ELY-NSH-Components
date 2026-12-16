//! 0510 FxConversionPanel: converting between two currencies: each picked, swapped with one key, the amount converted live at the cross rate. (compose e926d1c2)

use ely_nsh_base::{ButtonVariant, IconButtonVariant, IconGlyph, MonoReadoutVariant, NumberFieldVariant, NumberRange, PanelVariant, SelectItem, Size, StackVariant, button, icon_button, mono_readout, number_display, number_field, panel, select, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`FxConversionPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct FxConversionPanelProps {
    /// The currencies held.
    #[prop(default)]
    pub currencies: Prop<Vec<SharedString>>,
    /// Each currency's units per one unit of the first.
    #[prop(default)]
    pub rates: Prop<Vec<f64>>,
    /// LCD or framed rate window.
    #[prop(default)]
    pub variant: Prop<FxConversionPanelVariant>,
    /// The fields' size.
    #[prop(default)]
    pub size: Prop<Size>,
}

/// The looks of [`FxConversionPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum FxConversionPanelVariant {
    /// An LCD window.
    #[default]
    Lcd,
    /// A framed window.
    Frame,
}

/// What a [`FxConversionPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum FxConversionPanelEvent {
    /// The conversion was asked for.
    #[args(from, to, amount)]
    Convert(u32, u32, f64),
}

/// converting between two currencies: each picked, swapped with one key, the amount converted live at the cross rate.
#[component]
pub fn FxConversionPanel(props: FxConversionPanelProps, cx: Scope<FxConversionPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let from = signal(0u32);
            let to = signal(1u32);
            let amount = signal(100.0f64);
            let items = move || props.currencies.with(|c| c.iter().enumerate().map(|(i, n)| SelectItem::new(i.to_string(), n.clone())).collect::<Vec<_>>());
            let rate = move || props.rates.with(|r| match (r.get(from.get() as usize), r.get(to.get() as usize)) { (Some(a), Some(b)) if *a > 0.0 => b / a, _ => 0.0 });
            let name = move |i: u32| props.currencies.with(|c| c.get(i as usize).cloned().unwrap_or_default());
            panel().title(copy::FX_TITLE()).variant(PanelVariant::Ruled)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            select().label(copy::FX_FROM()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(from.get().to_string())))).size(props.size)
                                .on_change(move |v: &String| if let Ok(i) = v.parse() { from.set(i) })
                        )
                        .child(
                            icon_button().glyph(IconGlyph::Turn).label(copy::FX_SWAP()).variant(IconButtonVariant::Outline).size(props.size)
                                .on_press(move || { let f = from.get(); from.set(to.get()); to.set(f); })
                        )
                        .child(
                            select().label(copy::FX_TO()).items(Prop::bind(items)).value(Prop::bind(move || Some(SharedString::from(to.get().to_string())))).size(props.size)
                                .on_change(move |v: &String| if let Ok(i) = v.parse() { to.set(i) })
                        )
                )
                .child(
                    number_field().label(copy::FX_AMOUNT()).value(Prop::bind(move || amount.get())).range(NumberRange::new(0.0, 1e9, 0.01)).variant(NumberFieldVariant::Currency).size(props.size)
                        .on_change(move |v: &f64| amount.set(*v))
                )
                .child(
                    number_display().label(copy::FX_GET()).decimals(2).value(Prop::bind(move || amount.get() * rate())).unit(Prop::bind(move || name(to.get())))
                )
                .child(
                    mono_readout().label(copy::FX_RATE()).places(10).value(Prop::bind(move || SharedString::from(format!("{:.4}", rate()))))
                        .variant(Prop::bind(move || match props.variant.get() { FxConversionPanelVariant::Lcd => MonoReadoutVariant::Lcd, FxConversionPanelVariant::Frame => MonoReadoutVariant::Frame }))
                )
                .child(
                    button().label(copy::FX_CONVERT()).variant(ButtonVariant::Primary).size(props.size).on_press(move || cx.emit(FxConversionPanelEvent::Convert(from.get(), to.get(), amount.get())))
                )
        })
    })
}
