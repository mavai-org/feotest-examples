//! Check the shipping shopping fixture through the same HTTP client as the contract.
use std::collections::BTreeSet;

use feotest::service_contract::ServiceContract;
use feotest_examples::llm::ChatLlmProvider;
use feotest_examples::service_contracts::ShoppingBasketServiceContract;
use feotest_examples::shopping::ShoppingActionValidator;
use serde_json::Value;

#[test]
fn temperature_controls_valid_translations_and_exercises_all_four_failures() {
    let server = ChatLlmProvider::start_mock();
    let mut client = ChatLlmProvider::mock_at(&format!("{}/v1/chat/completions", server.url()));
    let mut failures = BTreeSet::new();
    let mut tokens = 0;
    let mut previous = 401;
    for (temperature, expected) in [(0.0, 396_u32), (0.3, 380), (0.5, 360), (1.0, 280)] {
        let mut valid = 0_u32;
        for _ in 0..400 {
            let reply = client.chat(
                ShoppingBasketServiceContract::default_system_prompt(),
                "Add 2 apples",
                "gpt-4o-mini",
                temperature,
            );
            assert!(reply.prompt_tokens() > 0 && reply.completion_tokens() > 0);
            tokens += reply.total_tokens();
            match ShoppingActionValidator::validate(&reply) {
                Ok(actions) => {
                    assert_eq!(actions[0].name(), "add");
                    valid += 1;
                }
                Err(violation) => {
                    let kind = match serde_json::from_str::<Value>(reply.content()) {
                        Err(_) => "malformed",
                        Ok(obj) if obj.get("operations").is_some() => "hallucinated",
                        Ok(obj) if obj["actions"][0].get("name").is_none() => "missing",
                        Ok(obj) => {
                            assert_eq!(obj["actions"][0]["name"], "purchase");
                            assert_eq!(violation.check(), "action");
                            "invalid"
                        }
                    };
                    failures.insert(kind);
                }
            }
        }
        println!("temperature {temperature:.1}: {valid}/400 valid");
        assert!(valid.abs_diff(expected) <= 18 && valid < previous);
        previous = valid;
    }
    assert_eq!(
        failures,
        BTreeSet::from(["malformed", "hallucinated", "missing", "invalid"])
    );
    assert_eq!(client.total_tokens_used(), tokens);
    client.reset_token_count();
    assert_eq!(client.total_tokens_used(), 0);
}

#[test]
fn clear_and_remove_instructions_keep_their_distinct_actions() {
    let server = ChatLlmProvider::start_mock();
    let client = ChatLlmProvider::mock_at(&format!("{}/v1/chat/completions", server.url()));
    for (input, expected) in [("Clear the basket", "clear"), ("Remove the milk", "remove")] {
        let actions = (0..5)
            .find_map(|_| {
                ShoppingActionValidator::validate(&client.chat("basket", input, "gpt-4o-mini", 0.0))
                    .ok()
            })
            .expect("expected a valid translation at temperature zero");
        assert_eq!(actions[0].name(), expected);
    }
}

#[test]
#[should_panic(expected = "127.0.0.1")]
fn mock_mode_rejects_external_endpoints_before_sending() {
    let _ = ChatLlmProvider::mock_at("https://example.invalid/v1/chat/completions");
}

#[test]
fn baseline_model_matches_the_request_sent_to_the_server() {
    let server = ChatLlmProvider::start_mock();
    let endpoint = format!("{}/v1/chat/completions", server.url());
    for requested in ["gpt-4o-mini", "gpt-4o", "gpt-4-turbo", "claude-haiku"] {
        let client = ChatLlmProvider::mock_at(&endpoint);
        let _ = client.chat("basket", "Remove the milk", requested, 0.3);
        let contract = ShoppingBasketServiceContract::with_llm(client).model(requested);
        let profile = contract.resolve_covariates();
        let model = profile.get("llm_model").unwrap();
        assert!(model.starts_with("mock/"));
        let calls: Vec<Value> = reqwest::blocking::Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .get(format!("{}/__mock/requests", server.url()))
            .query(&[("model", model)])
            .send()
            .unwrap()
            .error_for_status()
            .unwrap()
            .json()
            .unwrap();
        assert_eq!(calls.len(), 1);
        assert_eq!(calls[0]["body"]["model"], model);
        assert_eq!(calls[0]["body"]["temperature"], 0.3);
    }
}
