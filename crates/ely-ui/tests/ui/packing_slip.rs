//! 0692 PackingSlip: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{packing_slip};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(packing_slip().store("NORD").order("NS-1").rows(vec![vec!["LP-1".into(), "LAMP".into(), "1".into()]]).on_print(move || said.set("print".into()))))
}

#[test]
fn packing_slip_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:LP-1").unwrap(), "missing {}; on screen: {:?}", "text:LP-1", app.screen().texts());
    app.press("text:PRINT SLIP").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:print").unwrap(), "missing {}; on screen: {:?}", "text:said:print", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PS_BARS".into(), "QV0S0".into()), ("PS_COLUMNS".into(), "QV1S0 | QV1S1 | QV1S2".into()), ("PS_EMPTY".into(), "QV2S0".into()), ("PS_LINES".into(), "QV3S0".into()), ("PS_ORDER".into(), "QV4S0".into()), ("PS_PRINT".into(), "QV5S0".into()), ("PS_TERMS".into(), "QV6S0 | QV6S1 | QV6S2".into()), ("PS_TITLE".into(), "QV7S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(packing_slip().store("NORD").order("NS-1").rows(vec![vec!["LP-1".into(), "LAMP".into(), "1".into()]]).on_print(move || said.set("print".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(packing_slip().store("NORD").order("NS-1").rows(vec![vec!["LP-1".into(), "LAMP".into(), "1".into()]]).on_print(move || said.set("print".into()))))
}

#[test]
fn packing_slip_overrides_copy() {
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
