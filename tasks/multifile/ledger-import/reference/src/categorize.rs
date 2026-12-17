/// Descriptions containing `needle` (ignoring case) get `category`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rule {
    pub needle: String,
    pub category: String,
}

impl Rule {
    #[must_use]
    pub fn new(needle: &str, category: &str) -> Self {
        Self {
            needle: needle.to_string(),
            category: category.to_string(),
        }
    }
}

/// The category of the first rule whose needle appears in the description,
/// ignoring case, or `"uncategorized"`.
#[must_use]
pub fn categorize(description: &str, rules: &[Rule]) -> String {
    let lower = description.to_lowercase();
    rules
        .iter()
        .find(|r| lower.contains(&r.needle.to_lowercase()))
        .map_or_else(|| "uncategorized".to_string(), |r| r.category.clone())
}
