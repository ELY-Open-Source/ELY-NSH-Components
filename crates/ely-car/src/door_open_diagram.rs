//! 1632 DoorOpenDiagram: the car from above, a lamp at the bonnet, each door and the boot that lights while it is open, and a count of the open ones. (compose eaaaed5c)

use ely_nsh_base::{FrameVariant, LedIndicatorVariant, StackVariant, TextVariant, frame, led_indicator, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`DoorOpenDiagram`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct DoorOpenDiagramProps {
    /// The open ones: 0 bonnet, 1 front left, 2 front right, 3 rear left, 4 rear right, 5 boot.
    #[prop(default)]
    pub open: Prop<Vec<u32>>,
    /// Accent or signal lamps.
    #[prop(default)]
    pub variant: Prop<DoorOpenDiagramVariant>,
}

/// The looks of [`DoorOpenDiagram`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum DoorOpenDiagramVariant {
    /// Accent lamps.
    #[default]
    Accent,
    /// Signal lamps.
    Signal,
}

/// the car from above, a lamp at the bonnet, each door and the boot that lights while it is open, and a count of the open ones.
#[component]
pub fn DoorOpenDiagram(props: DoorOpenDiagramProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let names = ely_nsh_base::copy::parts(copy::DO_PARTS()).into_iter().collect::<Vec<_>>();
            let lamp = move |i: u32| led_indicator().label(names[i as usize].clone()).lit(Prop::bind(move || props.open.with(|o| o.contains(&i)))).on(copy::DO_OPEN()).off(copy::DO_SHUT())
              .variant(Prop::bind(move || match props.variant.get() { DoorOpenDiagramVariant::Accent => LedIndicatorVariant::Accent, DoorOpenDiagramVariant::Signal => LedIndicatorVariant::Signal }));
            frame().tag(copy::DO_TAG()).variant(FrameVariant::Ruler)
                .child(
                    stack().variant(StackVariant::Column)
                        .child(
                            lamp(0)
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    lamp(1)
                                )
                                .child(
                                    lamp(2)
                                )
                        )
                        .child(
                            stack().variant(StackVariant::Row)
                                .child(
                                    lamp(3)
                                )
                                .child(
                                    lamp(4)
                                )
                        )
                        .child(
                            lamp(5)
                        )
                        .child(
                            text().text(Prop::bind(move || SharedString::from(copy::DO_COUNT().replace("{n}", &props.open.with(|o| o.len()).to_string())))).variant(TextVariant::Muted)
                        )
                )
        })
    })
}
