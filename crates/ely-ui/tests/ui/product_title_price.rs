//! 0592 ProductTitlePrice: generated from compose; renders and answers its checks.

use ely_nsh_commerce::{product_title_price};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_title_price().brand("NORD").title("LAMP").price(39.0).was(52.0).currency("USD").stars(4).reviews(18).on_reviews(move || said.set("reviews".into()))))
}

#[test]
fn product_title_price_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("label:Price 39.00 USD").unwrap(), "missing {}; on screen: {:?}", "label:Price 39.00 USD", app.screen().texts());
    assert!(app.screen().matches("text:NORD").unwrap(), "missing {}; on screen: {:?}", "text:NORD", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("TP_OFF".into(), "QV0S0 {pct}".into()), ("TP_PRICE".into(), "QV1S0".into()), ("TP_REVIEWS".into(), "QV2S0 {n}".into()), ("TP_STARS".into(), "QV3S0".into()), ("TP_STARS_OF".into(), "QV4S0 {n} {total}".into()), ("TP_WAS".into(), "QV5S0 {price}".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_commerce::copy::register();
    ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_title_price().brand("NORD").title("LAMP").price(39.0).was(52.0).currency("USD").stars(4).reviews(18).on_reviews(move || said.set("reviews".into()))))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_commerce::copy::register(); ely_nsh_base::copy::set("commerce", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(product_title_price().brand("NORD").title("LAMP").price(39.0).was(52.0).currency("USD").stars(4).reviews(18).on_reviews(move || said.set("reviews".into()))))
}

#[test]
fn product_title_price_overrides_copy() {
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
