//! 0535 PayLaterOffer: generated from compose; renders and answers its checks.

use ely_nsh_banking::{pay_later_offer};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pay_later_offer().amount(200.0).currency("USD").on_choose(move || said.set("choose".into()))))
}

#[test]
fn pay_later_offer_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:50.00 USD").unwrap(), "missing {}; on screen: {:?}", "text:50.00 USD", app.screen().texts());
    app.press("text:CHOOSE PLAN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:choose").unwrap(), "missing {}; on screen: {:?}", "text:said:choose", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("PL_BODY".into(), "QV0S0 {part} {currency}".into()), ("PL_CHOOSE".into(), "QV1S0".into()), ("PL_LEARN".into(), "QV2S0".into()), ("PL_SHARE".into(), "QV3S0 {value}".into()), ("PL_TITLE".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pay_later_offer().amount(200.0).currency("USD").on_choose(move || said.set("choose".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(pay_later_offer().amount(200.0).currency("USD").on_choose(move || said.set("choose".into()))))
}

#[test]
fn pay_later_offer_overrides_copy() {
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
