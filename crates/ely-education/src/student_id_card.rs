//! 1022 StudentIdCard: a student's ID on screen: the school, the photo, name and number, the programme and expiry, a lamp showing it is valid, the barcode for doors and loans, and a key to add it to a wallet. (compose 06b0671c)

use ely_nsh_base::{AvatarVariant, BarcodeVariant, ButtonVariant, DescriptionListVariant, HeadingVariant, LedIndicatorVariant, PanelVariant, Size, StackVariant, avatar, barcode, button, description_list, heading, led_indicator, panel, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`StudentIdCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct StudentIdCardProps {
    /// The school.
    #[prop(default)]
    pub school: Prop<SharedString>,
    /// The student.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The student number.
    #[prop(default)]
    pub number: Prop<SharedString>,
    /// The ID photo.
    #[prop(default)]
    pub src: Prop<SharedString>,
    /// Programme and expiry.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The card is valid.
    #[prop(default)]
    pub lit: Prop<bool>,
    /// Inset or ruled panel.
    #[prop(default)]
    pub variant: Prop<StudentIdCardVariant>,
}

/// The looks of [`StudentIdCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum StudentIdCardVariant {
    /// An inset panel.
    #[default]
    Inset,
    /// A ruled panel.
    Ruled,
}

/// What a [`StudentIdCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum StudentIdCardEvent {
    /// Adding it to a wallet was asked for.
    Wallet,
}

/// a student's ID on screen: the school, the photo, name and number, the programme and expiry, a lamp showing it is valid, the barcode for doors and loans, and a key to add it to a wallet.
#[component]
pub fn StudentIdCard(props: StudentIdCardProps, cx: Scope<StudentIdCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            panel().title(props.school).meta(copy::ID_KIND())
                .variant(Prop::bind(move || match props.variant.get() { StudentIdCardVariant::Inset => PanelVariant::Inset, StudentIdCardVariant::Ruled => PanelVariant::Ruled }))
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            avatar().name(props.name).src(props.src).variant(AvatarVariant::Square).size(Size::Large)
                        )
                        .child(
                            stack().variant(StackVariant::Column)
                                .child(
                                    heading().text(props.name).index(props.number).variant(HeadingVariant::Title)
                                )
                                .child(
                                    description_list().title(copy::ID_DETAILS()).terms(split(copy::ID_TERMS())).details(props.facts).variant(DescriptionListVariant::Rows)
                                )
                                .child(
                                    led_indicator().label(copy::ID_STATUS()).lit(props.lit).on(copy::ID_VALID()).off(copy::ID_EXPIRED()).variant(LedIndicatorVariant::Signal).size(Size::Small)
                                )
                        )
                )
                .child(
                    barcode().value(props.number).label(copy::ID_BARCODE()).variant(BarcodeVariant::Ink)
                )
                .child(
                    button().label(copy::ID_WALLET()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || cx.emit(StudentIdCardEvent::Wallet))
                )
        })
    })
}
