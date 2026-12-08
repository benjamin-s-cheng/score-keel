mod score;

use score::{answer, cases, judge};

fn main() {
    let mut failed = 0;
    let rows: Vec<_> = cases()
        .iter()
        .map(|case| judge(case, answer(case.question)))
        .collect();
    for row in &rows {
        if !row.passed {
            failed += 1;
        }
        let mark = if row.passed { "ok" } else { "FAIL" };
        println!(
            "{mark}  {}  f1={:.3}  {}",
            row.id,
            row.f1,
            row.missing.join(",")
        );
    }
    println!("{} passed, {failed} failed", rows.len() - failed);
}
