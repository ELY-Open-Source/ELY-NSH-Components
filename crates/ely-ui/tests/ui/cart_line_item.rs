//! 0628 CartLineItem: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{cart_line_item};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_line_item().name("LAMP").detail("OAK").price(49.0).quantity(2).currency("USD").on_remove(move || said.set("remove".into()))))
}

#[test]
fn cart_line_item_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Line total 98.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Line total 98.00 USD", app.screen().texts());
    app.press("label:Remove item").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:remove").unwrap(), "missing {}; on screen: {:?}", "text:said:remove", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("CI_AMOUNT".into(), "QV0S0".into()), ("CI_QTY".into(), "QV1S0".into()), ("CI_REMOVE".into(), "QV2S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_line_item().name("LAMP").detail("OAK").price(49.0).quantity(2).currency("USD").on_remove(move || said.set("remove".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(cart_line_item().name("LAMP").detail("OAK").price(49.0).quantity(2).currency("USD").on_remove(move || said.set("remove".into()))))
}

#[test]
fn cart_line_item_overrides_copy() {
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
