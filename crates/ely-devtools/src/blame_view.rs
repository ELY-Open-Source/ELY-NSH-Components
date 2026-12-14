//! 1162 BlameView: who last touched each line: the file's lines under sticky commit bands, each band a commit with its author and age, and a tally of commits and lines. (compose 849b3d11)

use ely_nsh_base::{StackVariant, StickyHeaderVariant, TextVariant, stack, sticky_header, text};
use nsh_core::prelude::*;

use crate::copy;

/// The props of [`BlameView`].
#[derive(Debug, Clone, Copy, PartialEq, Props)]
pub struct BlameViewProps {
    /// Each band's commit, as hash, author and age.
    #[prop(default)]
    pub commits: Prop<Vec<SharedString>>,
    /// How many lines each commit holds, in order.
    #[prop(default)]
    pub counts: Prop<Vec<u32>>,
    /// The file's lines, band after band.
    #[prop(default)]
    pub lines: Prop<Vec<SharedString>>,
    /// Bands or rules.
    #[prop(default)]
    pub variant: Prop<BlameViewVariant>,
}

/// The looks of [`BlameView`].
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PropEnum)]
pub enum BlameViewVariant {
    /// Bands.
    #[default]
    Band,
    /// Rules.
    Rule,
}

/// What a [`BlameView`] reports.
#[derive(Debug, Clone, PartialEq, Event)]
pub enum BlameViewEvent {
    /// A line was pressed: its commit's index.
    #[args(commit)]
    Commit(u32),
}

/// who last touched each line: the file's lines under sticky commit bands, each band a commit with its author and age, and a tally of commits and lines.
#[component]
pub fn BlameView(props: BlameViewProps, cx: Scope<BlameViewEvent>) -> impl IntoElement {
    dynamic(move || {
        copy::track();
        untracked(|| {
            let owner = move |row: u32| props.counts.with(|c| { let mut left = row; c.iter().position(|n| if left < *n { true } else { left -= n; false }).unwrap_or(0) as u32 });
            stack().variant(StackVariant::Column)
                .child(
                    sticky_header().label(copy::BV_LABEL()).sections(props.commits).counts(props.counts).rows(props.lines)
                        .variant(Prop::bind(move || match props.variant.get() { BlameViewVariant::Band => StickyHeaderVariant::Band, BlameViewVariant::Rule => StickyHeaderVariant::Rule }))
                        .on_select(move |i: &u32| cx.emit(BlameViewEvent::Commit(owner(*i))))
                )
                .child(
                    text().variant(TextVariant::Muted).text(Prop::bind(move || SharedString::from(copy::BV_SUMMARY().replace("{n}", &props.commits.with(|c| c.len()).to_string()).replace("{total}", &props.lines.with(|l| l.len()).to_string()))))
                )
        })
    })
}
