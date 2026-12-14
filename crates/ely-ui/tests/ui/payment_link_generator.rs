//! 0545 PaymentLinkGenerator: generated from compose; renders and answers its checks.

use ely_nsh_banking::{payment_link_generator};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(payment_link_generator().base("pay://ely").currency("USD").on_share(move |l: &String| said.set(format!("share {l}").into())))))
}

#[test]
fn payment_link_generator_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    app.press("text:SHARE LINK").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:share pay://ely?amount=0.00&currency=USD&for=&reuse=0").unwrap(), "missing {}; on screen: {:?}", "text:said:share pay://ely?amount=0.00&currency=USD&for=&reuse=0", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("LK_AMOUNT".into(), "QV0S0".into()), ("LK_CODE".into(), "QV1S0".into()), ("LK_COPY".into(), "QV2S0".into()), ("LK_FOR".into(), "QV3S0".into()), ("LK_FOR_HINT".into(), "QV4S0".into()), ("LK_SHARE".into(), "QV5S0".into()), ("LK_USE".into(), "QV6S0".into()), ("LK_USES".into(), "QV7S0 | QV7S1".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_banking::copy::register();
    ely_nsh_base::copy::set("banking", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(payment_link_generator().base("pay://ely").currency("USD").on_share(move |l: &String| said.set(format!("share {l}").into())))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_banking::copy::register(); ely_nsh_base::copy::set("banking", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(scroll().h(px(600.0)).child(payment_link_generator().base("pay://ely").currency("USD").on_share(move |l: &String| said.set(format!("share {l}").into())))))
}

#[test]
fn payment_link_generator_overrides_copy() {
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
