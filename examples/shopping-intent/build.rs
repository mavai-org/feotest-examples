fn main() -> Result<(), String> {
    let contract = if std::env::var_os("CARGO_FEATURE_DEVELOPMENT").is_some() {
        "development.yaml"
    } else {
        "contract.yaml"
    };
    println!("cargo:rerun-if-env-changed=SHOPPING_INTENT_SERVICES");
    let services = std::env::var_os("SHOPPING_INTENT_SERVICES")
        .map_or_else(|| std::path::PathBuf::from("services.yaml"), Into::into);
    feotest_build::compile_with_bindings(contract, services, &[])
}
