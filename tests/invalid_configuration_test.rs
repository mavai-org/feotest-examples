//! Misconfiguration is rejected, not silently tolerated.
//!
//! A malformed threshold panics at construction. An infeasible run records a refusal.

use feotest::criteria::Criterion;
use feotest::model::ThresholdOrigin;
use feotest::ptest::ProbabilisticTest;
use feotest::ptest::builder::ThresholdApproach;

use feotest_examples::service_contracts::PaymentGatewayServiceContract;
use feotest_examples::service_contracts::payment_gateway::standard_charges;

/// A normative pass rate must lie in the open interval (0, 1).
#[test]
#[should_panic(expected = "pass rate must be in (0, 1)")]
fn pass_rate_above_one_is_rejected() {
    let _ = Criterion::<String>::meeting().pass_rate(1.5);
}

/// Under the default verification intent, a sample count too small to verify
/// the SLA at 95% confidence is rejected before the run starts. (Contrast the
/// smoke-intent tests, which tolerate undersizing with a warning.)
#[test]
fn verification_rejects_an_infeasible_sample_size() {
    let charges = standard_charges();
    let result = ProbabilisticTest::for_contract(PaymentGatewayServiceContract::new())
        .inputs(&charges)
        .approach(ThresholdApproach::ThresholdFirst {
            samples: 3,
            min_pass_rate: 0.9999,
        })
        .threshold_origin(ThresholdOrigin::Sla)
        .run();
    let record = result.verdict_record();
    assert!(record.is_refused());
    assert!(
        record
            .configuration_errors()
            .iter()
            .any(|error| error.code() == "COMPLIANCE_INFEASIBLE")
    );
    assert_eq!(record.execution().samples_executed(), 0);
}
