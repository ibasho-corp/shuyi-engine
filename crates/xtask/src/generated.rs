//! A block of generated text between two marker lines, read, replaced and
//! compared the same way everywhere (tickets 3513, 3516): CRLF read as LF,
//! the file's own line endings kept when it is written. A marker counts
//! only at the start of a line, so prose that quotes one is no block.

/// Where `marker` starts a line in `text`, at or after `from`.
fn find_line(text: &str, marker: &str, from: usize) -> Option<usize> {
    let mut at = from;
    loop {
        let found = at + text[at..].find(marker)?;
        if found == 0 || text.as_bytes()[found - 1] == b'\n' {
            return Some(found);
        }
        at = found + marker.len();
    }
}

/// Where the text between the markers starts and stops.
fn span(text: &str, begin: &str, end: &str) -> Option<(usize, usize)> {
    let start = find_line(text, begin, 0)? + begin.len();
    Some((start, find_line(text, end, start)?))
}

/// The text between `begin` and `end`, or `None` without both, `end`
/// after `begin`.
pub fn block<'a>(text: &'a str, begin: &str, end: &str) -> Option<&'a str> {
    span(text, begin, end).map(|(start, stop)| &text[start..stop])
}

/// `text` with the block between the markers made `body`, the text around
/// it kept byte for byte and the file's line endings kept.
pub fn replace_block(text: &str, begin: &str, end: &str, body: &str) -> Result<String, String> {
    let (start, stop) = span(text, begin, end)
        .ok_or_else(|| format!("no `{begin}` line followed by a `{end}` line"))?;
    let body = if text.contains("\r\n") {
        body.replace("\r\n", "\n").replace('\n', "\r\n")
    } else {
        body.to_owned()
    };
    Ok(format!("{}{body}{}", &text[..start], &text[stop..]))
}

/// Whether two texts are equal with CRLF read as LF.
pub fn same(a: &str, b: &str) -> bool {
    a.replace("\r\n", "\n") == b.replace("\r\n", "\n")
}

/// The lines of `text`, counted from 1, from `begin`'s to `end`'s, for
/// each such block.
pub fn block_lines(text: &str, begin: &str, end: &str) -> Vec<std::ops::RangeInclusive<usize>> {
    let line = |at: usize| text[..at].matches('\n').count() + 1;
    let mut ranges = Vec::new();
    let mut from = 0;
    while let Some(start) = find_line(text, begin, from) {
        let Some(stop) = find_line(text, end, start + begin.len()) else {
            break;
        };
        ranges.push(line(start)..=line(stop));
        from = stop + end.len();
    }
    ranges
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: &str = "<!-- b -->";
    const E: &str = "<!-- /b -->";

    #[test]
    fn a_block_is_found_and_replaced_keeping_the_line_endings() {
        let lf = format!("a\n{B}\nold\n{E}\nz\n");
        assert_eq!(block(&lf, B, E), Some("\nold\n"));
        let new = replace_block(&lf, B, E, "\nnew\n").unwrap();
        assert_eq!(new, format!("a\n{B}\nnew\n{E}\nz\n"));
        let crlf = lf.replace('\n', "\r\n");
        let new = replace_block(&crlf, B, E, "\nnew\n").unwrap();
        assert_eq!(new, format!("a\r\n{B}\r\nnew\r\n{E}\r\nz\r\n"));
    }

    #[test]
    fn a_missing_or_reversed_marker_is_no_block() {
        assert_eq!(block("a\nb\n", B, E), None);
        assert_eq!(block(&format!("{E}\n{B}\n"), B, E), None);
        assert!(replace_block(&format!("{E}\n{B}\n"), B, E, "x").is_err());
    }

    #[test]
    fn a_marker_quoted_in_a_line_is_no_marker() {
        let text = format!("Between `{B}` and `{E}`.\n{B}\nx\n{E}\n");
        assert_eq!(block(&text, B, E), Some("\nx\n"));
        assert_eq!(block_lines(&text, B, E), vec![2..=4]);
        assert_eq!(block(&format!("say `{B}` and `{E}`\n"), B, E), None);
    }

    #[test]
    fn same_reads_crlf_as_lf() {
        assert!(same("a\r\nb\r\n", "a\nb\n"));
        assert!(!same("a\n", "b\n"));
    }

    #[test]
    fn block_lines_lists_each_block() {
        let text = format!("a\n{B}\nx\n{E}\nb\n{B}\n{E}\n");
        assert_eq!(block_lines(&text, B, E), vec![2..=4, 6..=7]);
    }
}
