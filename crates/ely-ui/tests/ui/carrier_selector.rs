//! 0768 CarrierSelector: generated from compose; renders and answers its checks.

use ely_nsh_logistics::{carrier_selector};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carrier_selector().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).scores(vec![4, 3]).on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[test]
fn carrier_selector_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:FJORDEX").unwrap();
    assert!(app.settle(), "the app never settled");
    app.press("text:AWARD LOAD").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:book 1").unwrap(), "missing {}; on screen: {:?}", "text:said:book 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CR_BOOK".into(), "QV0S0".into()), ("CR_FORMAT".into(), "QV1S0 {n} {total}".into()), ("CR_LABEL".into(), "QV2S0".into()), ("CR_SCORE".into(), "QV3S0".into()), ("CR_STEP".into(), "QV4S0 {n} {total}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_logistics::copy::register();
    ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carrier_selector().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).scores(vec![4, 3]).on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_logistics::copy::register(); ely_nsh_base::copy::set("logistics", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(carrier_selector().carriers(vec!["NORDPOST".into(), "FJORDEX".into()]).scores(vec![4, 3]).on_book(move |i: &u32| said.set(format!("book {i}").into()))))
}

#[test]
fn carrier_selector_overrides_copy() {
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
