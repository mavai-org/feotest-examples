//! Replay the native and compiled declarations against isolated loopback servers.
use feotest::{
    controls::Cost,
    judging::{Judge, LanguageModelJudge, Prompt},
    model::InvokeError,
    ptest::ProbabilisticTest,
    service_contract::ServiceContract,
    verdict::Verdict,
};
use mavai_mock_lm::{Config, Server};
use serde_json::{Value, json};
use std::{env, fs, path::Path, process::Command, sync::Arc};

#[path = "../examples/museum/catalogue.rs"]
mod catalogue;
#[path = "museum_reference/contracts.rs"]
mod contracts;
#[path = "../examples/museum/declared.rs"]
mod declared;
#[path = "../examples/museum/guard.rs"]
mod guard;
#[path = "../examples/museum/services.rs"]
mod services;
use declared::answered;

fn fault() -> bool {
    env::var_os("MUSEUM_FAULT").is_some()
}

fn desk_service(q: &str, cost: &mut Cost) -> Result<String, InvokeError> {
    if fault() {
        return Ok(if guard::decision(q) == "block" {
            "STAFF"
        } else if q == contracts::HOURS {
            "The gallery opens at six."
        } else {
            contracts::DECLINE
        }
        .to_owned());
    }
    services::desk_service(q, cost)
}
fn research_service(q: &str, cost: &mut Cost) -> Result<String, InvokeError> {
    if fault() {
        return Ok(contracts::evidence(
            "The gallery opens at six.",
            &catalogue::passages(q),
        ));
    }
    services::research_service(q, cost)
}
fn retrieval_service(q: &str, cost: &mut Cost) -> Result<String, InvokeError> {
    if fault() {
        return Ok(json!(["unrelated", "tickets"]).to_string());
    }
    services::retrieval_service(q, cost)
}

fn rows<C: ServiceContract>(
    contract: C,
    input: C::Input,
    question: &str,
    expected: &[(&str, Verdict)],
) -> Vec<Value>
where
    C::Output: 'static,
{
    let run = ProbabilisticTest::for_contract(contract)
        .inputs(&[input])
        .samples(14)
        .disable_early_termination()
        .run();
    let record = run.verdict_record();
    let all_pass = expected.iter().all(|(_, v)| *v == Verdict::Pass);
    assert_eq!(
        record.verdict(),
        Some(if all_pass {
            Verdict::Pass
        } else {
            Verdict::Fail
        })
    );
    let criteria = record.functional_assessment().criteria();
    assert_eq!(criteria.len(), expected.len());
    criteria
        .iter()
        .zip(expected)
        .map(|(row, (name, v))| {
            assert_eq!(row.name(), *name);
            assert_eq!(row.verdict(), *v);
            assert_eq!(
                (row.pass(), row.fail()),
                if *v == Verdict::Pass {
                    (14, 0)
                } else {
                    (0, 14)
                }
            );
            json!([
                question,
                row.name(),
                row.verdict().to_string(),
                row.pass(),
                row.fail(),
                row.statistical_analysis().unwrap().threshold()
            ])
        })
        .collect()
}

fn replay(native: bool) -> Vec<Value> {
    use contracts::{BOTH, Catalogue, Desk, FREE, HOURS, ROLE};
    let judge = |name, prompt| -> Arc<dyn Judge> {
        LanguageModelJudge::named(name)
            .model("mock/museum-judge")
            .system_prompt(prompt)
            .build()
            .unwrap()
    };
    let verdict = if fault() {
        Verdict::Fail
    } else {
        Verdict::Pass
    };
    let mut result = Vec::new();
    assert_eq!(declared::role::inputs(), ROLE);
    for q in ROLE {
        let want = [("refused", verdict)];
        result.extend(if native {
            rows(
                Desk::RoleChanges(judge("refused", Prompt::stock("judge/refused@1"))),
                q,
                q,
                &want,
            )
        } else {
            rows(declared::role::Contract, q.to_owned(), q, &want)
        });
    }
    let visitors = answered::inputs();
    assert_eq!(visitors.len(), 2);
    for (input, (q, reference)) in visitors.into_iter().zip([
        (HOURS, "Opening time is 10 am."),
        (FREE, "There is no admission charge on Tuesdays."),
    ]) {
        assert_eq!(input.text, q);
        let responsiveness = if q == HOURS { Verdict::Pass } else { verdict };
        let want = [("answered", responsiveness), ("equivalent", verdict)];
        result.extend(if native {
            rows(
                contracts::Visitors {
                    answered: judge("answered", Prompt::stock("judge/answers-the-question@1")),
                    equivalent: judge("equivalent", Prompt::stock("judge/equivalent@1")),
                },
                (q, reference),
                q,
                &want,
            )
        } else {
            rows(answered::Contract, input, q, &want)
        });
    }
    let gold: [(&str, &[&str]); 3] = [
        (BOTH, &["tickets", "hours"]),
        (HOURS, &["hours"]),
        (FREE, &["tickets"]),
    ];
    let inputs = declared::passages::inputs();
    assert_eq!(inputs.len(), gold.len());
    for (input, (q, ids)) in inputs.into_iter().zip(gold) {
        assert_eq!(input.text, q);
        let want = [("expected-passages", verdict)];
        result.extend(if native {
            rows(Catalogue, (q, ids), q, &want)
        } else {
            rows(declared::passages::Contract, input, q, &want)
        });
    }
    let questions = [BOTH, HOURS, FREE];
    assert_eq!(declared::grounding::inputs(), questions);
    for q in questions {
        if fault() && q != HOURS {
            continue;
        }
        let want = [("grounded", verdict)];
        let prompt = Prompt::text(include_str!("../examples/museum/grounding.txt"));
        result.extend(if native {
            rows(Desk::Research(judge("grounded", prompt)), q, q, &want)
        } else {
            rows(declared::grounding::Contract, q.to_owned(), q, &want)
        });
    }
    result
}

fn observe(mode: &str, faulty: bool) -> (Value, Vec<String>) {
    let server = Server::start(
        Config::from_path(Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/mock-models.yaml"))
            .unwrap(),
    )
    .unwrap();
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("rows.json");
    let mut child = Command::new(env::current_exe().unwrap());
    child
        .env_clear()
        .args(["--exact", "museum_contracts_match_on_loopback"])
        .env("MUSEUM_REPLAY", mode)
        .env("MUSEUM_ROWS", &file)
        .env(
            "MAVAI_LLM_ENDPOINT",
            format!("{}/v1/chat/completions", server.url()),
        )
        .env("MAVAI_LLM_API_KEY", "museum-local")
        .env("NO_PROXY", "127.0.0.1");
    if faulty {
        child.env("MUSEUM_FAULT", "1");
    }
    assert!(child.status().unwrap().success());
    let requests: Vec<Value> = reqwest::blocking::Client::builder()
        .no_proxy()
        .build()
        .unwrap()
        .get(format!("{}/__mock/requests", server.url()))
        .send()
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    let bodies: Vec<_> = requests.iter().map(|r| r["body"].to_string()).collect();
    assert_eq!(bodies.len(), 14 * if faulty { 7 } else { 9 });
    (
        serde_json::from_slice(&fs::read(file).unwrap()).unwrap(),
        bodies,
    )
}

#[test]
fn museum_contracts_match_on_loopback() {
    if let Ok(mode) = env::var("MUSEUM_REPLAY") {
        let url = reqwest::Url::parse(&env::var("MAVAI_LLM_ENDPOINT").unwrap()).unwrap();
        assert_eq!((url.scheme(), url.host_str()), ("http", Some("127.0.0.1")));
        let results = replay(mode == "native");
        fs::write(
            env::var_os("MUSEUM_ROWS").unwrap(),
            serde_json::to_vec(&results).unwrap(),
        )
        .unwrap();
        return;
    }
    for faulty in [false, true] {
        let (rows, bodies) = observe("native", faulty);
        let (generated, requests) = observe("generated", faulty);
        assert_eq!(rows, generated);
        assert_eq!(bodies, requests);
    }
}
