//! 2145 ClanPanel: a clan: its mark and tag, its creed, members online of all, the roster by rank, and keys to invite or leave. (compose d6285785)

use ely_nsh_base::{ButtonVariant, DataTableVariant, HeadingVariant, LogoVariant, Size, StackVariant, button, data_table, heading, logo, stack, truncate};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ClanPanel`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ClanPanelProps {
    /// The clan.
    #[prop(default)]
    pub name: Prop<SharedString>,
    /// Its short tag.
    #[prop(default)]
    pub tag: Prop<SharedString>,
    /// What it stands for.
    #[prop(default)]
    pub creed: Prop<SharedString>,
    /// Each member: name, rank, last seen.
    #[prop(default)]
    pub rows: Prop<Vec<Vec<SharedString>>>,
    /// Members online.
    #[prop(default)]
    pub online: Prop<u32>,
    /// Striped or ledger roster.
    #[prop(default)]
    pub variant: Prop<ClanPanelVariant>,
}

/// The looks of [`ClanPanel`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ClanPanelVariant {
    /// Striped.
    #[default]
    Striped,
    /// A ledger.
    Ledger,
}

/// What a [`ClanPanel`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ClanPanelEvent {
    /// Invite was pressed.
    Invite,
    /// Leave was pressed.
    Leave,
}

/// a clan: its mark and tag, its creed, members online of all, the roster by rank, and keys to invite or leave.
#[component]
pub fn ClanPanel(props: ClanPanelProps, cx: Scope<ClanPanelEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let split = |s: SharedString| ely_nsh_base::copy::parts(s);
            stack().variant(StackVariant::Column)
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            logo().mark(props.tag).label(props.name).variant(LogoVariant::Stamp).size(Size::Small)
                        )
                        .child(
                            heading().text(props.name).variant(HeadingVariant::Title)
                                .index(Prop::bind(move || SharedString::from(copy::CL_ONLINE().replace("{n}", &props.online.get().to_string()).replace("{total}", &props.rows.with(|r| r.len()).to_string()))))
                        )
                )
                .child(
                    truncate().text(props.creed).lines(2u32).more(copy::CL_MORE()).less(copy::CL_LESS())
                )
                .child(
                    data_table().label(copy::CL_ROSTER()).columns(split(copy::CL_COLUMNS())).rows(props.rows).empty(copy::CL_EMPTY()).sort(copy::CL_SORT()).size(Size::Small)
                        .variant(Prop::bind(move || match props.variant.get() { ClanPanelVariant::Striped => DataTableVariant::Striped, ClanPanelVariant::Ledger => DataTableVariant::Ledger }))
                )
                .child(
                    stack().variant(StackVariant::Row)
                        .child(
                            button().label(copy::CL_INVITE()).variant(ButtonVariant::Primary).size(Size::Small).on_press(move || cx.emit(ClanPanelEvent::Invite))
                        )
                        .child(
                            button().label(copy::CL_LEAVE()).variant(ButtonVariant::Quiet).size(Size::Small).on_press(move || cx.emit(ClanPanelEvent::Leave))
                        )
                )
        })
    })
}
