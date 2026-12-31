use feotest::experiment::MeasureExperiment;
#[allow(clippy::type_complexity)] // The compiler emits boxed decision-service functions.
#[cfg_attr(not(feature = "development"), allow(dead_code))] // Exploration is used only on development inputs.
mod shopping {
    include!(concat!(env!("OUT_DIR"), "/feotest_contract.rs"));
}
fn main() {
    let destination = std::env::args_os().nth(1).expect("baseline directory");
    #[cfg(feature = "development")]
    if destination == "explore" {
        let output = std::env::args_os().nth(2).expect("exploration directory");
        shopping::explore(9, std::path::Path::new(&output)).expect("development exploration");
        return;
    }
    let samples = std::env::args()
        .nth(2)
        .map_or(6, |n| n.parse().expect("sample count"));
    let inputs = shopping::inputs();
    let (result, rows) = MeasureExperiment::builder()
        .service_contract_id("shopping-intent")
        .service_contract(shopping::Contract::new)
        .samples(samples)
        .inputs(&inputs)
        .baseline_dir(&destination)
        .build()
        .measure_decisions("routes-correctly");
    let file = std::fs::File::create(std::path::Path::new(&destination).join("trials.json"))
        .expect("open observations");
    serde_json::to_writer(file, &rows).expect("write observations");
    println!("{}", result.spec_path().expect("saved baseline").display());
}
