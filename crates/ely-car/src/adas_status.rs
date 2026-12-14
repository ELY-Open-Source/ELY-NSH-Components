//! 1622 AdasStatus: each driver assist with a lamp for off, standby or active, and its name. (compose eaaaed5c)

use ely_nsh_base::{PanelVariant, Size, StackVariant, StatusDotVariant, panel, stack, status_dot, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AdasStatus`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AdasStatusProps {
    /// Each assist's state: 0 off, 1 standby, 2 active.
    #[prop(default)]
    pub states: Prop<Vec<u32>>,
    /// Ruled or inset panel.
    #[prop(default)]
    pub variant: Prop<AdasStatusVariant>,
}

/// The looks of [`AdasStatus`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AdasStatusVariant {
    /// A ruled panel.
    #[default]
    Ruled,
    /// An inset panel.
    Inset,
}

/// each driver assist with a lamp for off, standby or active, and its name.
#[component]
pub fn AdasStatus(props: AdasStatusProps) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let words = ely_nsh_base::copy::parts(copy::AS_STATES()).into_iter().collect::<Vec<_>>();
            let rows = dynamic(move || {
              stack().variant(StackVariant::Column).children(ely_nsh_base::copy::parts(copy::AS_ASSISTS()).into_iter().zip(props.states.get()).map(|(n, s)| {
                let dot = match s { 2 => StatusDotVariant::Online, 1 => StatusDotVariant::Idle, _ => StatusDotVariant::Offline };
                stack().variant(StackVariant::Row).child(text().text(n)).child(status_dot().label(words[(s as usize).min(2)].clone()).variant(dot).size(Size::Small)).into_element()
              }).collect::<Vec<_>>())
            });
            panel().title(copy::AS_TITLE()).variant(Prop::bind(move || match props.variant.get() { AdasStatusVariant::Ruled => PanelVariant::Ruled, AdasStatusVariant::Inset => PanelVariant::Inset }))
                .child(
                    rows
                )
        })
    })
}
