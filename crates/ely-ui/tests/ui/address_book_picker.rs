//! 0635 AddressBookPicker: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{address_book_picker};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(address_book_picker().names(vec!["HOME".into(), "WORK".into()]).addresses(vec!["1 PIER".into(), "9 DOCK".into()]).on_change(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn address_book_picker_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:WORK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:pick 1").unwrap(), "missing {}; on screen: {:?}", "text:said:pick 1", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("AB_ADD".into(), "QV0S0".into()), ("AB_DEFAULT".into(), "QV1S0".into()), ("AB_EDIT".into(), "QV2S0".into()), ("AB_LABEL".into(), "QV3S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(address_book_picker().names(vec!["HOME".into(), "WORK".into()]).addresses(vec!["1 PIER".into(), "9 DOCK".into()]).on_change(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(address_book_picker().names(vec!["HOME".into(), "WORK".into()]).addresses(vec!["1 PIER".into(), "9 DOCK".into()]).on_change(move |i: &u32| said.set(format!("pick {i}").into()))))
}

#[test]
fn address_book_picker_overrides_copy() {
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
