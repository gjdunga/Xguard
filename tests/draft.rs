use std::cell::RefCell;

use serde_json::{Value, json};
use xguard::drafter::{
    CompositeDrafter, DraftContext, FreebuffConfig, FreebuffDrafter, ReplyDrafter, RulesDrafter,
    Transport,
};

fn ctx<'a>(message: &'a str, history: &'a [String], first: bool) -> DraftContext<'a> {
    DraftContext {
        sender: "alice",
        message,
        history,
        first_reply: first,
    }
}

#[test]
fn rules_drafter_greets_and_adds_opt_out_note_on_first_reply() {
    let d = RulesDrafter::default();
    let r = d.draft(&ctx("Hello there", &[], true)).unwrap();
    assert_eq!(r.via, "rules");
    assert!(r.text.contains("Hi, thanks for the message"));
    assert!(r.text.contains("Reply STOP"));
}

#[test]
fn rules_drafter_answers_questions_without_links() {
    let d = RulesDrafter::default();
    let r = d.draft(&ctx("How does this work?", &[], false)).unwrap();
    assert_eq!(r.via, "rules");
    assert!(!r.text.contains("http"));
    assert!(!r.text.contains("STOP"));
}

#[test]
fn rules_drafter_has_an_opt_out_acknowledgement() {
    let d = RulesDrafter::default();
    let r = d.draft(&ctx("thanks", &[], false)).unwrap();
    assert!(r.text.contains("welcome"));
}

struct FakeTransport {
    response: Result<Value, String>,
    last: RefCell<Option<(String, Value)>>,
}

impl FakeTransport {
    fn ok(content: &str) -> Self {
        Self {
            response: Ok(json!({
                "choices": [{ "message": { "role": "assistant", "content": content } }]
            })),
            last: RefCell::new(None),
        }
    }

    fn failing() -> Self {
        Self {
            response: Err("network down".into()),
            last: RefCell::new(None),
        }
    }
}

impl Transport for FakeTransport {
    fn post(&self, url: &str, bearer: &str, body: &Value) -> Result<Value, String> {
        assert_eq!(bearer, "fb_test_key");
        assert_eq!(url, "https://freebuff.com/api/v1/paid/chat/completions");
        assert_eq!(body["model"], "gpt-4o-mini");
        let system = body["messages"][0]["content"].as_str().unwrap();
        assert!(system.contains("Never include links"));
        *self.last.borrow_mut() = Some((url.to_string(), body.clone()));
        self.response.clone()
    }
}

fn fb_cfg() -> FreebuffConfig {
    FreebuffConfig {
        base_url: "https://freebuff.com/api/v1/paid".into(),
        api_key: "fb_test_key".into(),
        model: "gpt-4o-mini".into(),
    }
}

#[test]
fn freebuff_drafter_sends_the_right_request_and_returns_ai_text() {
    let fake = FakeTransport::ok("Hi Alice, glad you liked the post.");
    let d = FreebuffDrafter::new(fb_cfg(), Box::new(fake));

    let r = d.draft(&ctx("I liked your post!", &["Hello".into()], true)).unwrap();

    assert_eq!(r.via, "ai");
    assert_eq!(r.text, "Hi Alice, glad you liked the post.");
}

#[test]
fn freebuff_drafter_fails_on_empty_choices() {
    let fake = FakeTransport {
        response: Ok(json!({ "choices": [] })),
        last: RefCell::new(None),
    };
    let d = FreebuffDrafter::new(fb_cfg(), Box::new(fake));
    assert!(d.draft(&ctx("hi", &[], true)).is_err());
}

#[test]
fn composite_uses_ai_when_it_works() {
    let fake = FakeTransport::ok("AI reply");
    let d = CompositeDrafter::new(Some(FreebuffDrafter::new(fb_cfg(), Box::new(fake))));
    let r = d.draft(&ctx("hello", &[], true)).unwrap();
    assert_eq!(r.via, "ai");
    assert_eq!(r.text, "AI reply");
}

#[test]
fn composite_falls_back_to_rules_when_ai_fails() {
    let fake = FakeTransport::failing();
    let d = CompositeDrafter::new(Some(FreebuffDrafter::new(fb_cfg(), Box::new(fake))));
    let r = d.draft(&ctx("hello", &[], true)).unwrap();
    assert_eq!(r.via, "rules");
    assert!(r.text.contains("Hi, thanks"));
}
