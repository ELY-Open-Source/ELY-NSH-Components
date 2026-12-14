//! 1101 OwnershipTransfer: generated from compose; renders and answers its checks.

use ely_nsh_saas::{ownership_transfer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(ownership_transfer().workspace("Nord").people(vec!["Ana".into(), "Ben".into()]))))
}

#[test]
fn ownership_transfer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Your role will change to Admin immediately after transfer.").unwrap(), "missing {}; on screen: {:?}", "text:Your role will change to Admin immediately after transfer.", app.screen().texts());
    app.press("text:BEN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:HOLD TO TRANSFER").unwrap(), "missing {}; on screen: {:?}", "text:HOLD TO TRANSFER", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("OT_HOLD".into(), "QV0S0".into()), ("OT_TITLE".into(), "QV1S0".into()), ("OT_TO".into(), "QV2S0".into()), ("OT_TYPE".into(), "QV3S0 {name}".into()), ("OT_WARN".into(), "QV4S0".into()), ("OT_WARN_BODY".into(), "QV5S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(ownership_transfer().workspace("Nord").people(vec!["Ana".into(), "Ben".into()]))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(700.0)).child(ownership_transfer().workspace("Nord").people(vec!["Ana".into(), "Ben".into()]))))
}

#[test]
fn ownership_transfer_overrides_copy() {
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
