//! 0948 CertificateCard: proof a course was finished: the school's mark, the learner's name and the course, the date and certificate number, a code that checks it online, and keys to download or share it. (compose 06b0671c)

use ely_nsh_base::{DescriptionListVariant, FrameVariant, HeadingVariant, LogoVariant, QrCodeVariant, Size, StackVariant, TextVariant, button_group, description_list, frame, heading, logo, qr_code, stack, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`CertificateCard`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct CertificateCardProps {
    /// The school's name.
    #[prop(default)]
    pub school: Prop<SharedString>,
    /// The learner's name.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// The course finished.
    #[prop(default)]
    pub course: Prop<SharedString>,
    /// The date, the certificate number and the grade.
    #[prop(default)]
    pub facts: Prop<Vec<SharedString>>,
    /// The address that checks it.
    #[prop(default)]
    pub link: Prop<SharedString>,
    /// Bracket or ruler frame.
    #[prop(default)]
    pub variant: Prop<CertificateCardVariant>,
}

/// The looks of [`CertificateCard`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum CertificateCardVariant {
    /// A bracket frame.
    #[default]
    Bracket,
    /// A ruler frame.
    Ruler,
}

/// What a [`CertificateCard`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum CertificateCardEvent {
    /// Download (0) or share (1) was pressed.
    #[args(key)]
    Action(u32),
}

/// proof a course was finished: the school's mark, the learner's name and the course, the date and certificate number, a code that checks it online, and keys to download or share it.
#[component]
pub fn CertificateCard(props: CertificateCardProps, cx: Scope<CertificateCardEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            frame().tag(copy::CF_TAG()).variant(Prop::bind(move || match props.variant.get() { CertificateCardVariant::Bracket => FrameVariant::Bracket, CertificateCardVariant::Ruler => FrameVariant::Ruler }))
                .child(
                    stack().variant(StackVariant::Center)
                        .child(
                            logo().mark(props.school).label(props.school).variant(LogoVariant::Stamp).size(Size::Small)
                        )
                        .child(
                            text().text(copy::CF_AWARDED()).variant(TextVariant::Muted)
                        )
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Display)
                        )
                        .child(
                            text().text(props.course).variant(TextVariant::Body)
                        )
                        .child(
                            description_list().title(copy::CF_DETAILS()).terms(split(copy::CF_TERMS())).details(props.facts).variant(DescriptionListVariant::Cells)
                        )
                        .child(
                            qr_code().value(props.link).label(copy::CF_QR()).caption(props.link).variant(QrCodeVariant::Ink).size(Size::Small)
                        )
                        .child(
                            button_group().label(copy::CF_ACTIONS()).items(split(copy::CF_KEYS())).size(Size::Small).on_press(move |i: &u32| cx.emit(CertificateCardEvent::Action(*i)))
                        )
                )
        })
    })
}
