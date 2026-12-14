//! 0171 CommandPalette: typing narrows the commands; Return runs the highlighted one.

use ely_nsh_base::{command_palette, CommandPaletteVariant};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let got = signal(-1_i64);
    view().child(command_palette().label("palette").placeholder("find").groups(vec!["routing".into(), "system".into()]).commands(vec![vec!["arm all".into(), "mute bus".into()], vec!["save slot".into()]]).variant(CommandPaletteVariant::Inline).on_run(move |e: &ely_nsh_base::CommandPaletteEvent| {
        let ely_nsh_base::CommandPaletteEvent::Run(a, b) = e;
        got.set((*a * 10 + *b) as i64);
    })).child(text(move || format!("got:{}", got.get())))
}

#[test]
fn it_reports_the_choice() {
    let (mut app, _) = start::<Probe>();
    app.type_text("label:find", "save\n").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.shows("got:10"), "{:?}", app.screen().texts());
}
