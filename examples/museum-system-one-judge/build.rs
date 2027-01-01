use feotest_build::{Binding, Scalar};
use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let services = "mavai-services.yaml";
    println!("cargo:rerun-if-changed={services}");
    for (contract, module) in [
        ("museum-hours.yaml", "museum"),
        ("qualify-reference-checker.yaml", "qualify"),
    ] {
        println!("cargo:rerun-if-changed={contract}");
        feotest_build::compile_with_bindings(
            contract,
            services,
            &[Binding::factory(
                "fixture-desk",
                "crate::desk",
                &[("precision", Scalar::Number)],
            )],
        )?;
        fs::rename(
            out.join("feotest_contract.rs"),
            out.join(format!("{module}.rs")),
        )
        .map_err(|e| e.to_string())?;
    }
    Ok(())
}
