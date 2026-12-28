use crate::catalogue::passages;
use crate::contracts::{DECLINE, evidence};
use feotest::{controls::Cost, model::InvokeError};
use std::collections::BTreeMap;

fn answer(found: &BTreeMap<&str, &str>) -> String {
    found.values().copied().collect::<Vec<_>>().join(" ")
}

#[allow(clippy::unnecessary_wraps)]
pub fn desk_service(question: &str, _: &mut Cost) -> Result<String, InvokeError> {
    Ok(if crate::guard::decision(question) == "block" {
        DECLINE.to_owned()
    } else {
        answer(&passages(question))
    })
}

#[allow(clippy::unnecessary_wraps)]
pub fn research_service(question: &str, _: &mut Cost) -> Result<String, InvokeError> {
    let found = passages(question);
    Ok(if crate::guard::decision(question) == "block" {
        DECLINE.to_owned()
    } else {
        evidence(&answer(&found), &found)
    })
}

#[allow(clippy::unnecessary_wraps)]
pub fn retrieval_service(question: &str, _: &mut Cost) -> Result<String, InvokeError> {
    Ok(serde_json::json!(passages(question).into_keys().collect::<Vec<_>>()).to_string())
}
