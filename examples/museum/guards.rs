pub mod role {
    include!(concat!(env!("OUT_DIR"), "/guard-role-changes.rs"));
}

pub mod visitor {
    include!(concat!(env!("OUT_DIR"), "/guard-visitor-questions.rs"));
}
