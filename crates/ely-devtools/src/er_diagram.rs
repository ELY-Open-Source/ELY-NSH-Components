//! 1227 ErDiagram: a database's shape: each table as a card listing its columns and types, and the foreign keys between them. (compose 849b3d11)

use ely_nsh_base::{CardVariant, DescriptionListVariant, ListVariant, Size, StackVariant, card, description_list, list, stack};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`ErDiagram`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct ErDiagramProps {
    /// The tables.
    #[prop(default)]
    pub tables: Prop<Vec<SharedString>>,
    /// The columns of every table.
    #[prop(default)]
    pub columns: Prop<Vec<SharedString>>,
    /// Each column's table.
    #[prop(default)]
    pub owners: Prop<Vec<u32>>,
    /// Each column's type.
    #[prop(default)]
    pub types: Prop<Vec<SharedString>>,
    /// The foreign keys, as from and to.
    #[prop(default)]
    pub relations: Prop<Vec<SharedString>>,
    /// Outline or ink cards.
    #[prop(default)]
    pub variant: Prop<ErDiagramVariant>,
}

/// The looks of [`ErDiagram`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum ErDiagramVariant {
    /// Outlined.
    #[default]
    Outline,
    /// Ink.
    Ink,
}

/// What a [`ErDiagram`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum ErDiagramEvent {
    /// A table was opened.
    #[args(table)]
    Table(u32),
}

/// a database's shape: each table as a card listing its columns and types, and the foreign keys between them.
#[component]
pub fn ErDiagram(props: ErDiagramProps, cx: Scope<ErDiagramEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let cards = dynamic(move || stack().variant(StackVariant::Grid).columns(3).children(props.tables.get().into_iter().enumerate().map(move |(t, name)| { let own = props.owners.with(|o| (0..o.len()).filter(|i| o[*i] == t as u32).collect::<Vec<_>>());
                card().title(name.clone()).body("").meta(SharedString::from(copy::ER_COLUMNS().replace("{n}", &own.len().to_string()))).action(copy::ER_OPEN())
                    .variant(match props.variant.get() { ErDiagramVariant::Outline => CardVariant::Outline, ErDiagramVariant::Ink => CardVariant::Ink })
                    .on_action(move || cx.emit(ErDiagramEvent::Table(t as u32)))
                    .child(description_list().title("").variant(DescriptionListVariant::Rows)
                        .terms(props.columns.with(|c| own.iter().map(|i| c.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()))
                        .details(props.types.with(|y| own.iter().map(|i| y.get(*i).cloned().unwrap_or_default()).collect::<Vec<_>>()))) })).into_element());
            stack().variant(StackVariant::Column)
                .child(
                    cards
                )
                .child(
                    list().label(copy::ER_KEYS()).items(props.relations).empty(copy::ER_NO_KEYS()).variant(ListVariant::Rows).size(Size::Small)
                )
        })
    })
}
