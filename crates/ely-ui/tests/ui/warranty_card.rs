//! 0660 WarrantyCard: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{warranty_card};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warranty_card().product("LAMP").serial("SN-88412").used(0.25).ends("2027-04-02").on_claim(move || said.set("claim".into()))))
}

#[test]
fn warranty_card_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:SN-88412").unwrap(), "missing {}; on screen: {:?}", "text:SN-88412", app.screen().texts());
    app.press("text:FILE CLAIM").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:claim").unwrap(), "missing {}; on screen: {:?}", "text:said:claim", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("WC_CLAIM".into(), "QV0S0".into()), ("WC_ENDS".into(), "QV1S0 {when}".into()), ("WC_FORMAT".into(), "QV2S0 {value}".into()), ("WC_SERIAL".into(), "QV3S0".into()), ("WC_USED".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warranty_card().product("LAMP").serial("SN-88412").used(0.25).ends("2027-04-02").on_claim(move || said.set("claim".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(warranty_card().product("LAMP").serial("SN-88412").used(0.25).ends("2027-04-02").on_claim(move || said.set("claim".into()))))
}

#[test]
fn warranty_card_overrides_copy() {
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
