//! 2482 TollPlaza: generated from compose; renders and answers its checks.

use ely_nsh_gov::{toll_plaza};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(toll_plaza().lanes(vec!["Lane 1".into(), "Lane 2".into()]).open(vec!["Lane 1".into()]).vehicles(vec![220.0, 0.0]).takings(48210.0).on_open(move |v: &Vec<String>| said.set(format!("open {}", v.len()).into())))))
}

#[test]
fn toll_plaza_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:/^Lane 2$/i").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:open 2").unwrap(), "missing {}; on screen: {:?}", "text:said:open 2", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_LANES".into(), "QV0S0".into()), ("TP_MONEY".into(), "QV1S0".into()), ("TP_SERIES".into(), "QV2S0".into()), ("TP_TAKINGS".into(), "QV3S0".into()), ("TP_TRAFFIC".into(), "QV4S0".into()), ("TP_UNIT".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_gov::copy::register();
    ely_nsh_base::copy::set("gov", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(toll_plaza().lanes(vec!["Lane 1".into(), "Lane 2".into()]).open(vec!["Lane 1".into()]).vehicles(vec![220.0, 0.0]).takings(48210.0).on_open(move |v: &Vec<String>| said.set(format!("open {}", v.len()).into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_gov::copy::register(); ely_nsh_base::copy::set("gov", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(1600.0)).child(toll_plaza().lanes(vec!["Lane 1".into(), "Lane 2".into()]).open(vec!["Lane 1".into()]).vehicles(vec![220.0, 0.0]).takings(48210.0).on_open(move |v: &Vec<String>| said.set(format!("open {}", v.len()).into())))))
}

#[test]
fn toll_plaza_overrides_copy() {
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
