//! 1856 MessageActionsMenu: what can be done to a held message: a row of quick reactions over reply, forward, copy, pin and edit keys, and delete set apart in red. (compose 514165b9)

use ely_nsh_base::{ActionSheetVariant, SegmentedControlVariant, Size, StackVariant, action_sheet, segmented_control, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`MessageActionsMenu`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct MessageActionsMenuProps {
    /// Shown while true.
    #[prop(default)]
    pub open: Prop<bool>,
    /// The held message, shown at the top.
    #[prop(default)]
    pub preview: Prop<SharedString>,
    /// A sheet or a joined stack.
    #[prop(default)]
    pub variant: Prop<MessageActionsMenuVariant>,
}

/// The looks of [`MessageActionsMenu`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum MessageActionsMenuVariant {
    /// A grouped sheet.
    #[default]
    Grouped,
    /// A joined stack.
    Joined,
}

/// What a [`MessageActionsMenu`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum MessageActionsMenuEvent {
    /// A quick reaction was picked.
    #[args(emoji)]
    React(u32),
    /// An action was picked: 0 reply, 1 forward, 2 copy, 3 pin, 4 edit, 5 delete.
    #[args(action)]
    Act(u32),
    /// The menu closed.
    Close,
}

/// what can be done to a held message: a row of quick reactions over reply, forward, copy, pin and edit keys, and delete set apart in red.
#[component]
pub fn MessageActionsMenu(props: MessageActionsMenuProps, cx: Scope<MessageActionsMenuEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let shown = dynamic(move || if props.open.get() { segmented_control().label(copy::MA_QUICK()).items(split(copy::MA_EMOJI())).value(u32::MAX).variant(SegmentedControlVariant::Outline).size(Size::Small)
              .on_change(move |i: &u32| cx.emit(MessageActionsMenuEvent::React(*i))).into_element() } else { spacer().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    shown
                )
                .child(
                    action_sheet().open(props.open).title(copy::MA_TITLE()).message(props.preview).actions(split(copy::MA_ACTIONS())).danger(copy::MA_DELETE()).cancel(copy::MA_CANCEL())
                        .variant(Prop::bind(move || match props.variant.get() { MessageActionsMenuVariant::Grouped => ActionSheetVariant::Grouped, MessageActionsMenuVariant::Joined => ActionSheetVariant::Joined }))
                        .on_select(move |i: &u32| cx.emit(MessageActionsMenuEvent::Act(*i)))
                        .on_cancel(move || cx.emit(MessageActionsMenuEvent::Close))
                )
        })
    })
}
