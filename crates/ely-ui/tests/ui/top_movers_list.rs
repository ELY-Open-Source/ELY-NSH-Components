//! 0372 TopMoversList: generated from compose; renders and answers its checks.

use ely_nsh_finance::{top_movers_list};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_movers_list().boards(vec![vec!["NVDA|+6.1%".into()], vec!["INTC|-4.2%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn top_movers_list_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:NVDA").unwrap(), "missing {}; on screen: {:?}", "text:NVDA", app.screen().texts());
    app.press("text:LOSERS").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:INTC").unwrap(), "missing {}; on screen: {:?}", "text:INTC", app.screen().texts());
    app.press("text:INTC").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 0").unwrap(), "missing {}; on screen: {:?}", "text:said:open 0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TM_ACTIVE".into(), "QV0S0".into()), ("TM_BOARD".into(), "QV1S0".into()), ("TM_EMPTY".into(), "QV2S0".into()), ("TM_GAINERS".into(), "QV3S0".into()), ("TM_LOSERS".into(), "QV4S0".into()), ("TM_TITLE".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_movers_list().boards(vec![vec!["NVDA|+6.1%".into()], vec!["INTC|-4.2%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(top_movers_list().boards(vec![vec!["NVDA|+6.1%".into()], vec!["INTC|-4.2%".into()]])
    .on_select(move |i: &u32| said.set(format!("open {i}").into()))))
}

#[test]
fn top_movers_list_overrides_copy() {
    let pre_app = crate::start_bare::<PreCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let pre = crate::screen_texts(&pre_app);
    let mut live = crate::start_bare::<LiveCopyProbe>(nsh_core::time::Clock::manual(std::time::SystemTime::UNIX_EPOCH));
    let before = crate::screen_texts(&live);
    live.press_key("ctrl+shift+f12").unwrap();
    assert!(live.settle(), "the app never settled");
    let after = crate::screen_texts(&live);
    assert_eq!(after, pre, "live override diverged from pre-set mount");
    assert_ne!(after, before, "overriding copy did not change visible text");
    assert!(after.iter().any(|t| t.to_uppercase().contains("QV")), "missing override token on screen: {after:?}");
}
