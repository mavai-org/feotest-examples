use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    for name in [
        "guard-role-changes",
        "guard-visitor-questions",
        "desk-role-changes",
        "desk-visitor-questions",
        "retrieved-passages",
        "supported-answer",
    ] {
        feotest_build::compile_with_bindings(
            format!("examples/museum/{name}.yaml"),
            "examples/museum/services.yaml",
            &[
                feotest_build::Binding::bare("museum-guard", "crate::guard_service"),
                feotest_build::Binding::bare("visitor-desk", "crate::desk_service"),
                feotest_build::Binding::bare("catalogue", "crate::retrieval_service"),
                feotest_build::Binding::bare("research-desk", "crate::research_service"),
            ],
        )?;
        // The compiler emits one module per call. Keep each under its contract name.
        fs::rename(
            out.join("feotest_contract.rs"),
            out.join(format!("{name}.rs")),
        )
        .map_err(|error| error.to_string())?;
    }
    Ok(())
}
