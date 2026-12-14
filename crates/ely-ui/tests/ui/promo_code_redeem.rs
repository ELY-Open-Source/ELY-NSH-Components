//! 1115 PromoCodeRedeem: generated from compose; renders and answers its checks.

use ely_nsh_saas::{promo_code_redeem};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(promo_code_redeem().applied("WINTER20").error("Expired 1 Dec").on_remove(move || said.set("remove".into()))))
}

#[test]
fn promo_code_redeem_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:Expired 1 Dec").unwrap(), "missing {}; on screen: {:?}", "text:Expired 1 Dec", app.screen().texts());
    app.press("label:/WINTER20$/").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PO_APPLY".into(), "QV0S0".into()), ("PO_CODE".into(), "QV1S0".into()), ("PO_FAILED".into(), "QV2S0".into()), ("PO_HINT".into(), "QV3S0".into()), ("PO_REMOVE".into(), "QV4S0 {label}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_saas::copy::register();
    ely_nsh_base::copy::set("saas", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(promo_code_redeem().applied("WINTER20").error("Expired 1 Dec").on_remove(move || said.set("remove".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_saas::copy::register(); ely_nsh_base::copy::set("saas", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(promo_code_redeem().applied("WINTER20").error("Expired 1 Dec").on_remove(move || said.set("remove".into()))))
}

#[test]
fn promo_code_redeem_overrides_copy() {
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
