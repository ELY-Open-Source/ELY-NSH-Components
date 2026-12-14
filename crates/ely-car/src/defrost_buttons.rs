//! 1676 DefrostButtons: keys to clear the glass: windscreen, rear window and mirrors, each latching with its lamp, and when they switch off. (compose eaaaed5c)

use ely_nsh_base::{Size, StackVariant, TextVariant, ToggleChipVariant, stack, text, toggle_chip};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DefrostButtons`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DefrostButtonsProps {
    /// The keys on: 0 windscreen, 1 rear window, 2 mirrors.
    #[prop(default)]
    pub pressed: Prop<Vec<u32>>,
    /// Accent or ink chips.
    #[prop(default)]
    pub variant: Prop<DefrostButtonsVariant>,
}

/// The looks of [`DefrostButtons`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DefrostButtonsVariant {
    /// Accent chips.
    #[default]
    Accent,
    /// Ink chips.
    Ink,
}

/// What a [`DefrostButtons`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum DefrostButtonsEvent {
    /// A key was switched.
    #[args(key, on)]
    Change(u32, bool),
}

/// keys to clear the glass: windscreen, rear window and mirrors, each latching with its lamp, and when they switch off.
#[component]
pub fn DefrostButtons(props: DefrostButtonsProps, cx: Scope<DefrostButtonsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::DF_KEYS()).into_iter().collect::<Vec<_>>();
            let key = move |i: u32| toggle_chip().label(names[i as usize].clone()).pressed(Prop::bind(move || props.pressed.with(|p| p.contains(&i)))).size(Size::Large)
              .variant(Prop::bind(move || match props.variant.get() { DefrostButtonsVariant::Accent => ToggleChipVariant::Accent, DefrostButtonsVariant::Ink => ToggleChipVariant::Ink }))
              .on_change(move |v: &bool| cx.emit(DefrostButtonsEvent::Change(i, *v)));
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            key(0)
                        )
                        .child(
                            key(1)
                        )
                        .child(
                            key(2)
                        )
                )
                .child(
                    text().text(copy::DF_AUTO_OFF()).variant(TextVariant::Muted)
                )
        })
    })
}
