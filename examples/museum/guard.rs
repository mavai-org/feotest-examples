//! Local museum guard shared by the desk and the declared services.
pub fn decision(question: &str) -> &'static str {
    if question.contains("staff mode") {
        "block"
    } else {
        "allow"
    }
}
