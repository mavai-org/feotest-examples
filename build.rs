use std::{env, fs, path::PathBuf};

fn main() -> Result<(), String> {
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo supplies OUT_DIR"));
    for name in ["guard-role-changes", "guard-visitor-questions"] {
        feotest_build::compile(
            format!("examples/museum/{name}.yaml"),
            "examples/museum/services.yaml",
            ("museum-guard", "crate::guard_service"),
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
