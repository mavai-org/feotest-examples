//! Check that visitor information names the free admission day.
use feotest::{controls::Cost, model::InvokeError, ptest::ProbabilisticTest, verdict::Verdict};

#[path = "../../museum/catalogue.rs"]
mod catalogue;

mod generated {
    include!(concat!(env!("OUT_DIR"), "/feotest_contract.rs"));
}

fn visitor_answer(question: &str, _: &mut Cost) -> Result<String, InvokeError> {
    Ok(catalogue::passages(question)
        .into_values()
        .collect::<Vec<_>>()
        .join(" "))
}

fn main() {
    let result = ProbabilisticTest::for_contract(generated::Contract)
        .inputs(&generated::inputs())
        .samples(32)
        .disable_early_termination()
        .run();
    let record = result.verdict_record();
    let criterion = &record.functional_assessment().criteria()[0];
    println!("{}: {} of 32 passed", criterion.name(), criterion.pass());
    assert_eq!(record.verdict(), Some(Verdict::Pass));
}

#[cfg(test)]
mod tests {
    use super::*;
    use feotest::service_contract::ServiceContract;

    #[test]
    fn admission_answers_pass_and_hours_alone_fails() {
        let contract = generated::Contract;
        let criteria = contract.criteria();
        let passes = |question: &String| {
            let answer = contract.invoke(question, &mut Cost::new("museum")).unwrap();
            criteria.evaluate(&answer, None)[0].passed()
        };
        let inputs = generated::inputs();
        assert_eq!(inputs.len(), 2);
        assert!(inputs.iter().all(passes));
        assert!(!passes(&String::from("When does the gallery open?")));
    }
}
