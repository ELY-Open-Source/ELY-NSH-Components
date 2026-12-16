//! 0956 AttendanceRoll: taking the register: the date, present, absent and total counts, every student with their number to tick, keys to mark all present, and a key that submits the roll. (compose 06b0671c)

use ely_nsh_base::{ButtonVariant, CheckboxGroupVariant, HeadingVariant, KpiStripVariant, Size, StackVariant, button, checkbox_group, heading, kpi_strip, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`AttendanceRoll`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct AttendanceRollProps {
    /// The session date.
    #[prop(default)]
    pub date: Prop<SharedString>,
    /// The students.
    #[prop(default)]
    pub names: Prop<Vec<SharedString>>,
    /// Each student's number.
    #[prop(default)]
    pub numbers: Prop<Vec<SharedString>>,
    /// Who is marked present.
    #[prop(default)]
    pub present: Prop<Vec<SharedString>>,
    /// List or cards.
    #[prop(default)]
    pub variant: Prop<AttendanceRollVariant>,
}

/// The looks of [`AttendanceRoll`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum AttendanceRollVariant {
    /// A list.
    #[default]
    List,
    /// Cards.
    Card,
}

/// What a [`AttendanceRoll`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum AttendanceRollEvent {
    /// The roll was submitted with these present.
    #[args(present)]
    Submit(Vec<String>),
}

/// taking the register: the date, present, absent and total counts, every student with their number to tick, keys to mark all present, and a key that submits the roll.
#[component]
pub fn AttendanceRoll(props: AttendanceRollProps, cx: Scope<AttendanceRollEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            let here = signal(Vec::<String>::new());
            effect(move || here.set(props.present.with(|p| p.iter().map(|s| s.to_string()).collect())));
            let counts = move || { let n = props.names.with(|n| n.len()); let h = here.with(|h| h.len()); vec![h.to_string().into(), (n.saturating_sub(h)).to_string().into(), n.to_string().into()] };
            stack().variant(StackVariant::Column)
                .child(
                    heading().text(props.date).index(copy::AR_INDEX()).variant(HeadingVariant::Section)
                )
                .child(
                    kpi_strip().label(copy::AR_TOTALS()).items(split(copy::AR_COUNTS())).values(Prop::bind(counts)).variant(KpiStripVariant::Strip)
                )
                .child(
                    checkbox_group().label(copy::AR_LABEL()).items(props.names).hints(props.numbers).value(Prop::bind(move || here.with(|h| h.iter().map(|s| SharedString::from(s.clone())).collect::<Vec<_>>())))
                        .variant(Prop::bind(move || match props.variant.get() { AttendanceRollVariant::List => CheckboxGroupVariant::List, AttendanceRollVariant::Card => CheckboxGroupVariant::Card }))
                        .on_change(move |v: &Vec<String>| here.set(v.clone()))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::AR_ALL()).variant(ButtonVariant::Outline).size(Size::Small).on_press(move || here.set(props.names.with(|n| n.iter().map(|s| s.to_string()).collect())))
                        )
                        .child(
                            button().label(copy::AR_SUBMIT()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(AttendanceRollEvent::Submit(here.get())))
                        )
                )
        })
    })
}
