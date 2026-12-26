use std::collections::BTreeMap;

pub const TEN: &str = "The gallery opens at ten.";
pub const TUESDAY: &str = "Entry is free on Tuesdays.";

pub fn passages(question: &str) -> BTreeMap<&'static str, &'static str> {
    let mut found = BTreeMap::new();
    if question.contains("gallery") {
        found.insert("hours", TEN);
    }
    if question.contains("entry") {
        found.insert("tickets", TUESDAY);
    }
    found
}
