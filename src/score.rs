const STOP: &[&str] = &["the", "a", "was", "on", "in", "of", "source"];

fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut word = String::new();
    for ch in text.chars() {
        if ch.is_ascii_alphanumeric() || ch == '\'' {
            word.push(ch.to_ascii_lowercase());
        } else if !word.is_empty() {
            if !STOP.contains(&word.as_str()) {
                out.push(std::mem::take(&mut word));
            } else {
                word.clear();
            }
        }
    }
    if !word.is_empty() && !STOP.contains(&word.as_str()) {
        out.push(word);
    }
    out
}

pub fn token_f1(prediction: &str, gold: &str) -> f64 {
    let pred = tokens(prediction);
    let mut expected = tokens(gold);
    if pred.is_empty() || expected.is_empty() {
        return 0.0;
    }
    let mut common = 0.0;
    for word in &pred {
        if let Some(at) = expected.iter().position(|item| item == word) {
            common += 1.0;
            expected.remove(at);
        }
    }
    let precision = common / pred.len() as f64;
    let recall = common / (common + expected.len() as f64);
    if precision + recall == 0.0 {
        return 0.0;
    }
    2.0 * precision * recall / (precision + recall)
}

pub struct Case {
    pub id: &'static str,
    pub question: &'static str,
    pub gold: &'static str,
    pub min_f1: f64,
    pub must_include: &'static [&'static str],
}

pub struct Row {
    pub id: &'static str,
    pub f1: f64,
    pub missing: Vec<&'static str>,
    pub passed: bool,
}

pub fn judge(case: &Case, prediction: &str) -> Row {
    let f1 = token_f1(prediction, case.gold);
    let missing: Vec<_> = case
        .must_include
        .iter()
        .copied()
        .filter(|phrase| !prediction.contains(phrase))
        .collect();
    let passed = f1 >= case.min_f1 && missing.is_empty();
    Row {
        id: case.id,
        f1,
        missing,
        passed,
    }
}

pub fn answer(question: &str) -> &'static str {
    let lowered = question.to_ascii_lowercase();
    if lowered.contains("basil") || lowered.contains("potted") {
        return "The basil was potted on 2 March 2026. Source tomatoes.md.";
    }
    if lowered.contains("springs") || lowered.contains("corne") {
        return "The Corne uses 25g springs. Source keyboard.md.";
    }
    "I don't have that in the bench notes."
}

pub fn cases() -> Vec<Case> {
    vec![
        Case {
            id: "basil-date",
            question: "When was the basil potted?",
            gold: "The basil was potted on 2 March 2026. Source tomatoes.md.",
            min_f1: 0.45,
            must_include: &["2 March 2026", "tomatoes.md"],
        },
        Case {
            id: "shift-key",
            question: "Where did the shift key end up?",
            gold: "Shift went back on the pinky. Source keyboard.md.",
            min_f1: 0.34,
            must_include: &["pinky"],
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basil_passes_and_shift_stays_red() {
        let rows: Vec<_> = cases()
            .iter()
            .map(|case| judge(case, answer(case.question)))
            .collect();
        assert!(rows[0].passed, "basil should pass");
        assert!(!rows[1].passed, "shift should fail");
        assert_eq!(rows[1].missing, vec!["pinky"]);
    }
}
