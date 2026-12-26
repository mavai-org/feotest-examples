fn main() -> Result<(), String> {
    feotest_build::compile(
        "contract.yaml",
        "services.yaml",
        ("museum-catalogue", "crate::visitor_answer"),
    )
}
