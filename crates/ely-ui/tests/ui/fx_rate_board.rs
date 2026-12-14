//! 0376 FxRateBoard: generated from compose; renders and answers its checks.

use ely_nsh_finance::{fx_rate_board};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fx_rate_board().pairs(vec!["EUR/USD".into()]).rates(vec![vec!["1.0841".into(), "1.0843".into()]]).rising(vec![0])))
}

#[test]
fn fx_rate_board_answers_its_checks() {
    let (app, _) = start::<Probe>();
    assert!(app.screen().matches("text:EUR/USD").unwrap(), "missing {}; on screen: {:?}", "text:EUR/USD", app.screen().texts());
    assert!(app.screen().matches("label:Bid rate 1.0841").unwrap(), "missing {}; on screen: {:?}", "label:Bid rate 1.0841", app.screen().texts());
}

fn copy_overrides() -> std::collections::BTreeMap<String, String> {
    std::collections::BTreeMap::from([("FX_ASK".into(), "QV0S0".into()), ("FX_BID".into(), "QV1S0".into()), ("FX_DOWN".into(), "QV2S0".into()), ("FX_TITLE".into(), "QV3S0".into()), ("FX_UP".into(), "QV4S0".into())])
}

#[component]
fn PreCopyProbe() -> impl IntoElement {
    ely_nsh_finance::copy::register();
    ely_nsh_base::copy::set("finance", copy_overrides()).unwrap();
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fx_rate_board().pairs(vec!["EUR/USD".into()]).rates(vec![vec!["1.0841".into(), "1.0843".into()]]).rising(vec![0])))
}

#[component]
fn LiveCopyProbe() -> impl IntoElement {
    on_key("ctrl+shift+f12", |_| { ely_nsh_finance::copy::register(); ely_nsh_base::copy::set("finance", copy_overrides()).unwrap(); });
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(fx_rate_board().pairs(vec!["EUR/USD".into()]).rates(vec![vec!["1.0841".into(), "1.0843".into()]]).rising(vec![0])))
}

#[test]
fn fx_rate_board_overrides_copy() {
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
