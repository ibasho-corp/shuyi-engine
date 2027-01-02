//! The plan's own lines of the report: its notes on the stage and each
//! entrant's lines, split at line breaks, and none of them a stage's title.

use super::PlaytestOutput;

/// `lines`, each split at its line breaks.
pub(super) fn split(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .flat_map(|line| line.split('\n'))
        .map(|line| line.strip_suffix('\r').unwrap_or(line).to_owned())
        .collect()
}

/// Refuses a line of any of `outputs` that is the title of one of them:
/// the reusable workflow finds each stage's block by its title, and would
/// start it at that line.
pub(super) fn check(outputs: &[PlaytestOutput]) -> Result<(), String> {
    let titles: Vec<&str> = outputs
        .iter()
        .map(|o| o.title.as_str())
        .filter(|title| !title.is_empty())
        .collect();
    let mut lines = outputs.iter().flat_map(|o| {
        o.notes
            .iter()
            .chain(o.entrants.iter().flat_map(|p| &p.lines))
    });
    match lines.find(|line| titles.contains(&line.as_str())) {
        Some(line) => Err(format!(
            "the playtest plan's line `{line}` is a stage's title, which the report's \
             blocks are found by: word it another way"
        )),
        None => Ok(()),
    }
}

#[cfg(test)]
mod tests;
