//! Refresh the committed baselines with the local payment and shopping services.
use std::path::Path;

use feotest::experiment::MeasureExperiment;
use feotest::service_contract::ServiceContract;
use feotest_examples::llm::ChatLlmProvider;
use feotest_examples::service_contracts::{
    PaymentGatewayServiceContract, ShoppingBasketServiceContract,
    payment_gateway::standard_charges, shopping_basket::standard_instructions,
};

fn main() {
    assert!(
        ChatLlmProvider::is_mock_mode(),
        "regeneration requires mock mode"
    );
    assert!(
        std::env::var_os("MAVAI_LLM_ENDPOINT").is_none(),
        "regeneration starts its own loopback server"
    );
    let output = std::env::args_os()
        .nth(1)
        .expect("pass the baseline directory");
    let dir = Path::new(&output);
    let payment = PaymentGatewayServiceContract::new();
    MeasureExperiment::builder()
        .service_contract_id(payment.id())
        .service_contract(PaymentGatewayServiceContract::new)
        .inputs(&standard_charges())
        .samples(200)
        .covariates(vec!["region".into()], payment.resolve_covariates())
        .baseline_dir(dir)
        .build()
        .run();
    for temperature in [0.3, 0.7] {
        let factory = move || ShoppingBasketServiceContract::new().temperature(temperature);
        let shopping = factory();
        MeasureExperiment::builder()
            .service_contract_id(shopping.id())
            .service_contract(factory)
            .inputs(&standard_instructions())
            .samples(1000)
            .covariates(
                shopping
                    .covariates()
                    .iter()
                    .map(|c| c.key().to_string())
                    .collect(),
                shopping.resolve_covariates(),
            )
            .baseline_dir(dir)
            .build()
            .run();
    }
}
