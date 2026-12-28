pub mod role {
    include!(concat!(env!("OUT_DIR"), "/desk-role-changes.rs"));
}
#[allow(clippy::redundant_clone)] // feotest-build 0.1.0 clones the JSON view in generated code.
pub mod passages {
    include!(concat!(env!("OUT_DIR"), "/retrieved-passages.rs"));
}
pub mod grounding {
    include!(concat!(env!("OUT_DIR"), "/supported-answer.rs"));
}
pub mod answered {
    include!(concat!(env!("OUT_DIR"), "/desk-visitor-questions.rs"));
}
