//! 1854 ReadReceipts: who has read a message: a delivery line with ticks, the readers' avatars in a stack, and a key that lists each reader with the time. (compose 514165b9)

use ely_nsh_base::{AvatarGroupVariant, CaptionVariant, DescriptionListVariant, IconGlyph, IconVariant, Size, StackVariant, avatar_group, caption, description_list, icon, spacer, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ReadReceipts`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ReadReceiptsProps {
    /// Who has read it.
    #[prop(default)]
    pub readers: Prop<Vec<SharedString>>,
    /// When each read it.
    #[prop(default)]
    pub times: Prop<Vec<SharedString>>,
    /// How many it was sent to.
    #[prop(default)]
    pub total: Prop<u32>,
    /// Stacked or in a row.
    #[prop(default)]
    pub variant: Prop<ReadReceiptsVariant>,
}

/// The looks of [`ReadReceipts`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ReadReceiptsVariant {
    /// Stacked avatars.
    #[default]
    Stack,
    /// Avatars in a row.
    Row,
}

/// What a [`ReadReceipts`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ReadReceiptsEvent {
    /// The reader list was opened.
    Details,
}

/// who has read a message: a delivery line with ticks, the readers' avatars in a stack, and a key that lists each reader with the time.
#[component]
pub fn ReadReceipts(props: ReadReceiptsProps, cx: Scope<ReadReceiptsEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let open = signal(false);
            let shown = dynamic(move || if open.get() { description_list().title(copy::RR_TITLE()).terms(props.readers.get()).details(props.times.get()).variant(DescriptionListVariant::Rows).into_element() } else { spacer().into_element() });
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            icon().glyph(IconGlyph::Check).variant(IconVariant::Accent).size(Size::Small)
                        )
                        .child(
                            caption().variant(CaptionVariant::Note).text(Prop::bind(move || SharedString::from(copy::RR_COUNT().replace("{n}", &props.readers.with(|r| r.len()).to_string()).replace("{total}", &props.total.get().to_string()))))
                        )
                )
                .child(
                    avatar_group().names(props.readers).label(copy::RR_LABEL()).max(4u32).overflow(copy::RR_OVERFLOW()).more(copy::RR_MORE()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ReadReceiptsVariant::Stack => AvatarGroupVariant::Stack, ReadReceiptsVariant::Row => AvatarGroupVariant::Row }))
                        .on_press(move || { open.update(|o| *o = !*o); cx.emit(ReadReceiptsEvent::Details) })
                )
                .child(
                    shown
                )
        })
    })
}
