//! 0678 CampaignLanding: generated from compose; renders and answers its checks.

use ely_commerce::{campaign_landing};
use nsh_core::prelude::*;

use crate::start;

#[component]
fn Probe() -> impl IntoElement {
    let said = signal(SharedString::from("-"));
    scroll().child(view().child(text(move || format!("said:{}", said.get()))).child(campaign_landing().title("SPRING").offers(vec!["LAMPS".into()]).values(vec!["-30%".into()]).on_shop(move || said.set("shop".into()))))
}

#[test]
fn campaign_landing_answers_its_checks() {
    let (mut app, _) = start::<Probe>();
    assert!(app.screen().matches("text:-30%").unwrap(), "missing {}; on screen: {:?}", "text:-30%", app.screen().texts());
    app.press("text:SHOP CAMPAIGN").unwrap();
    assert!(app.settle(), "the app never settled");
    assert!(app.screen().matches("text:said:shop").unwrap(), "missing {}; on screen: {:?}", "text:said:shop", app.screen().texts());
}
