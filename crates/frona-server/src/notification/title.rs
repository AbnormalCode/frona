/// Keep the request actionable even when the sending agent is unavailable.
pub(crate) fn agent_title(name: Option<&str>, subject: &str) -> String {
    match name.map(str::trim).filter(|name| !name.is_empty()) {
        Some(name) => format!("{name} — {subject}"),
        None => subject.to_owned(),
    }
}

#[cfg(test)]
mod tests {
    use super::agent_title;

    #[test]
    fn sender_precedes_the_subject() {
        assert_eq!(agent_title(Some(" Nova "), "Question"), "Nova — Question");
        assert_eq!(
            agent_title(Some("Atlas"), "App 'Calendar' started"),
            "Atlas — App 'Calendar' started"
        );
    }

    #[test]
    fn unavailable_sender_keeps_the_subject() {
        for name in [None, Some("  ")] {
            assert_eq!(agent_title(name, "Approval required"), "Approval required");
        }
    }
}
