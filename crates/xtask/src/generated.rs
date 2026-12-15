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

/// Where the whole block is, from the start of its `begin` line to the end
/// of its `end` marker: `Ok(None)` with neither marker, and an error when
/// one is missing, repeated, or `end` comes first. A writer refuses that
/// text, which would leave a stale block beside a new one (ticket 2099).
pub fn whole_span(text: &str, begin: &str, end: &str) -> Result<Option<(usize, usize)>, ()> {
    let all = |marker: &str| {
        let mut found = Vec::new();
        let mut from = 0;
        while let Some(at) = find_line(text, marker, from) {
            found.push(at);
            from = at + marker.len();
        }
        found
    };
    match (all(begin).as_slice(), all(end).as_slice()) {
        ([], []) => Ok(None),
        ([start], [stop]) if start < stop => Ok(Some((*start, stop + end.len()))),
        _ => Err(()),
    }
}

/// An error naming `path` and the `command` that writes the block, when
/// `text`'s block between the markers isn't `body` (CRLF read as LF), or
/// the markers aren't there once each, in order.
pub fn check_block(
    text: &str,
    begin: &str,
    end: &str,
    body: &str,
    path: &str,
    command: &str,
) -> Option<String> {
    if !matches!(whole_span(text, begin, end), Ok(Some(_))) {
        return Some(format!(
            "{path}: the markers `{begin}` and `{end}` must be there once each, in order; \
             put them back, then run `{command}`"
        ));
    }
    let found = block(text, begin, end)?;
    (!same(found, body)).then(|| {
        format!(
            "{path}: the block between `{begin}` and `{end}` is stale or edited by hand; \
             run `{command}`"
        )
    })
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
    fn the_whole_span_needs_each_marker_once_in_order() {
        let text = format!("a\n{B}\nx\n{E}\nz\n");
        let (start, stop) = whole_span(&text, B, E).unwrap().unwrap();
        assert_eq!(&text[start..stop], format!("{B}\nx\n{E}"));
        assert_eq!(whole_span("a\n", B, E), Ok(None));
        for broken in [
            format!("{B}\nx\n"),
            format!("x\n{E}\n"),
            format!("{E}\n{B}\n"),
            format!("{text}{B}\ny\n{E}\n"),
        ] {
            assert_eq!(whole_span(&broken, B, E), Err(()), "{broken}");
        }
        // A marker quoted inside a line is no marker.
        assert_eq!(
            whole_span(&format!("{text}say `{E}`\n"), B, E),
            whole_span(&text, B, E)
        );
    }

    #[test]
    fn check_block_passes_an_equal_block_and_names_the_command_otherwise() {
        let lf = format!("a\n{B}\nx\n{E}\n");
        assert_eq!(check_block(&lf, B, E, "\nx\n", "f.md", "cmd"), None);
        let crlf = lf.replace('\n', "\r\n");
        assert_eq!(check_block(&crlf, B, E, "\nx\n", "f.md", "cmd"), None);
        let stale = check_block(&lf, B, E, "\ny\n", "f.md", "cmd").unwrap();
        assert!(
            stale.starts_with("f.md: ") && stale.contains("run `cmd`"),
            "{stale}"
        );
        for broken in ["a\n".to_owned(), format!("{E}\n{B}\n"), format!("{B}\n")] {
            let error = check_block(&broken, B, E, "", "f.md", "cmd").unwrap();
            assert!(error.contains("once each, in order"), "{error}");
        }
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
