use feotest::{
    controls::Cost, experiment::MeasureExperiment, model::InvokeError, ptest::ProbabilisticTest,
};
use std::{
    path::PathBuf,
    sync::atomic::{AtomicUsize, Ordering},
};

#[allow(dead_code)]
mod qualify {
    include!(concat!(env!("OUT_DIR"), "/qualify.rs"));
}
// The compiler emits boxed service closures for the desk binding.
#[allow(dead_code, clippy::type_complexity)]
mod museum {
    include!(concat!(env!("OUT_DIR"), "/museum.rs"));
}

fn desk(_precision: f64) -> impl Fn(&str, &mut Cost) -> Result<String, InvokeError> {
    let ticket = AtomicUsize::new(0);
    move |input, _| {
        let i = ticket.fetch_add(1, Ordering::Relaxed);
        Ok(match i % 10 {
            1 => "Every Monday.",
            2 => "Check at reception.",
            _ if input.starts_with("Wann") => "Heute um sechs.",
            _ => "Closed on Mondays.",
        }
        .into())
    }
}

fn main() {
    let records = PathBuf::from(std::env::var_os("MUSEUM_RECORDS").unwrap());
    let qualified = MeasureExperiment::builder()
        .service_contract_id("qualify-reference-checker")
        .service_contract(qualify::Contract::new)
        .inputs(&qualify::inputs())
        .samples(2)
        .baseline_dir(records.join("qualification"))
        .build()
        .run();
    assert_eq!(
        qualified.spec().statistics.per_criterion.as_ref().unwrap()["agrees-with-human"].successes,
        2
    );

    MeasureExperiment::builder()
        .service_contract_id("museum-hours")
        .service_contract(museum::Contract::new)
        .inputs(&museum::inputs())
        .samples(10)
        .baseline_dir(records.join("measure"))
        .build()
        .run();
    museum::explore(10, &records.join("explore")).unwrap();
    museum::optimize("sweep", 10, &records.join("optimize")).unwrap();
    let test = ProbabilisticTest::for_contract(museum::Contract::new())
        .inputs(&museum::inputs())
        .samples(10)
        .disable_early_termination()
        .run();
    let xml = feotest::reporting::VerdictXmlWriter::write_record(
        test.verdict_record(),
        Some(&std::env::var("MUSEUM_TIMESTAMP").unwrap()),
    );
    std::fs::write(records.join("verdict.xml"), xml).unwrap();
}
