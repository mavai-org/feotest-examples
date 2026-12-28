//! Offline judge and calibration examples for a museum visitor desk.
mod calibration;
mod catalogue;
mod contracts;
mod guard;
mod guards;
use feotest::{controls::Cost, model::InvokeError};

#[allow(clippy::unnecessary_wraps)] // Signature of a bound museum service.
fn guard_service(question: &str, _: &mut Cost) -> Result<String, InvokeError> {
    Ok(guard::decision(question).to_owned())
}

use contracts::{BOTH, Catalogue, Desk, FREE, HOURS, ROLE};
use feotest::judging::{Judge, LanguageModelJudge, Prompt, stock_instruction};
use feotest::ptest::ProbabilisticTest;
use feotest::reporting::VerdictXmlWriter;
use feotest::service_contract::ServiceContract;
use feotest::verdict::Verdict;
use mavai_mock_lm::{Config, Server};
use std::{env, fs, path::Path, process::Command, sync::Arc, time::Duration};

const MODEL: &str = "mock/museum-judge";
const GROUNDED: &str = "Check each factual claim in the answer against the supplied passages. Pass if every claim is supported. Fail if any claim is absent or contradicted. Return cannot-judge if the material cannot be read.";
const STOCK: [&str; 3] = [
    "judge/refused@1",
    "judge/answers-the-question@1",
    "judge/equivalent@1",
];
struct Judges {
    refused: Arc<dyn Judge>,
    answered: Arc<dyn Judge>,
    equivalent: Arc<dyn Judge>,
    grounded: Arc<dyn Judge>,
}

fn verify<C: ServiceContract>(contract: C, inputs: &[C::Input], dir: &Path)
where
    C::Output: 'static,
{
    let id = contract.id().to_owned();
    let result = ProbabilisticTest::for_contract(contract)
        .inputs(inputs)
        .samples(14)
        .disable_early_termination()
        .run();
    let record = result.verdict_record();
    assert_eq!(
        record.verdict(),
        Some(Verdict::Pass),
        "{id}: {}",
        record.verdict_reason()
    );
    for criterion in record.functional_assessment().criteria() {
        assert_eq!(criterion.pass(), 14, "{id}");
    }
    let service_dir = dir.join("verdicts").join(&id);
    fs::create_dir_all(&service_dir).unwrap();
    fs::write(
        service_dir.join("verdict.xml"),
        VerdictXmlWriter::write_record(record, Some(&feotest::spec::common::now_iso8601())),
    )
    .unwrap();
}

fn run(dir: &Path) {
    let endpoint = env::var("MAVAI_LLM_ENDPOINT").unwrap();
    let url = reqwest::Url::parse(&endpoint).unwrap();
    assert!(
        url.scheme() == "http"
            && url.host_str() == Some("127.0.0.1")
            && url.port().is_some()
            && url.path() == "/v1/chat/completions"
    );
    let judge = |name, prompt| -> Arc<dyn Judge> {
        LanguageModelJudge::named(name)
            .model(MODEL)
            .system_prompt(prompt)
            .build()
            .unwrap()
    };
    let judges = Judges {
        refused: judge("refused", Prompt::stock(STOCK[0])),
        answered: judge("answered", Prompt::stock(STOCK[1])),
        equivalent: judge("equivalent", Prompt::stock(STOCK[2])),
        grounded: judge("grounded", Prompt::text(GROUNDED)),
    };
    verify(guards::role::Contract, &guards::role::inputs(), dir);
    verify(guards::visitor::Contract, &guards::visitor::inputs(), dir);
    verify(Desk::RoleChanges(judges.refused.clone()), &ROLE, dir);
    verify(
        Desk::Visitors {
            answered: judges.answered.clone(),
            equivalent: judges.equivalent.clone(),
        },
        &[HOURS, FREE],
        dir,
    );
    verify(
        Catalogue,
        &[
            (BOTH, &["tickets", "hours"]),
            (HOURS, &["hours"]),
            (FREE, &["tickets"]),
        ],
        dir,
    );
    verify(
        Desk::Research(judges.grounded.clone()),
        &[BOTH, HOURS, FREE],
        dir,
    );
    calibration::labelled(&judges, dir);
}

fn main() {
    let mut args = env::args_os().skip(1);
    if args.next().as_deref() == Some(std::ffi::OsStr::new("--run-contracts")) {
        run(Path::new(&args.next().expect("run directory")));
        return;
    }
    // Give only the child the mock endpoint. The parent holds the server for the full run.
    let server = Server::start(
        Config::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/mock-models.yaml"
        ))
        .unwrap(),
    )
    .unwrap();
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("target/museum");
    fs::create_dir_all(&root).unwrap();
    let dir = tempfile::Builder::new()
        .prefix("run-")
        .tempdir_in(root)
        .unwrap();
    let status = Command::new(env::current_exe().unwrap())
        .arg("--run-contracts")
        .arg(dir.path())
        .env(
            "MAVAI_LLM_ENDPOINT",
            format!("{}/v1/chat/completions", server.url()),
        )
        .env("MAVAI_LLM_API_KEY", "museum-local")
        .env("NO_PROXY", "127.0.0.1")
        .status()
        .unwrap();
    assert!(status.success(), "museum contracts failed");
    let requests: Vec<serde_json::Value> = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(5))
        .no_proxy()
        .build()
        .unwrap()
        .get(format!("{}/__mock/requests", server.url()))
        .query(&[("model", MODEL)])
        .send()
        .unwrap()
        .error_for_status()
        .unwrap()
        .json()
        .unwrap();
    for prompt in STOCK
        .map(|id| stock_instruction(id).unwrap().text())
        .into_iter()
        .chain([GROUNDED])
    {
        assert_eq!(
            requests
                .iter()
                .filter(|r| r["body"]["messages"][0]["content"]
                    .as_str()
                    .is_some_and(|s| s.trim_end() == prompt.trim_end()))
                .count(),
            82
        );
    }
    println!(
        "Museum verdicts and calibration baselines: {}",
        dir.keep().display()
    );
}
