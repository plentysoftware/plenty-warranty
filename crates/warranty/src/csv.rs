//! Spreadsheet rows (0.20.4's `Csv`): any CSV read (commas, semicolons or tabs, guessed from the first line; quotes;
//! line breaks inside quotes; blank rows skipped), and one written with a formula guard (a cell that starts like a
//! formula is kept as words). Our own small reader, so files read exactly as 0.20.4 read them.

/// The rows of a CSV.
pub fn read(text: &str) -> Vec<Vec<String>> {
    let t = text.strip_prefix('\u{feff}').unwrap_or(text);
    let first = t.split(['\n', '\r']).next().unwrap_or("");
    let mut sep = ',';
    let mut best = 0;
    for c in [',', ';', '\t'] {
        let n = first.chars().filter(|x| *x == c).count();
        if n > best {
            best = n;
            sep = c;
        }
    }
    let mut rows = Vec::new();
    let mut row: Vec<String> = Vec::new();
    let mut cell = String::new();
    let mut quoted = false;
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if quoted {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    quoted = false;
                }
            } else {
                cell.push(c);
            }
        } else if c == '"' {
            quoted = true;
        } else if c == sep {
            row.push(std::mem::take(&mut cell));
        } else if c == '\r' {
        } else if c == '\n' {
            row.push(std::mem::take(&mut cell));
            if row.iter().any(|x| !x.trim().is_empty()) {
                rows.push(std::mem::take(&mut row));
            } else {
                row.clear();
            }
        } else {
            cell.push(c);
        }
    }
    row.push(cell);
    if row.iter().any(|x| !x.trim().is_empty()) {
        rows.push(row);
    }
    rows
}

/// One cell written: a formula-like start kept as words (`'=…`), quotes where needed.
pub fn cell(s: &str) -> String {
    let formula = s
        .chars()
        .next()
        .is_some_and(|c| matches!(c, '=' | '+' | '-' | '@' | '\t' | '\r'))
        && crate::json::java_double(s).is_none();
    let v = if formula {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if v.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", v.replace('"', "\"\""))
    } else {
        v
    }
}

/// Rows written, each line ending `\r\n`.
pub fn write(rows: &[Vec<String>]) -> String {
    let mut out = String::new();
    for r in rows {
        out.push_str(&r.iter().map(|c| cell(c)).collect::<Vec<_>>().join(","));
        out.push_str("\r\n");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // 0.20.4's CsvTest, as vectors
    #[test]
    fn quotes_commas_and_lines() {
        let rows = read("a,b,c\r\n\"x, y\",\"say \"\"hi\"\"\",\"two\nlines\"\n\n");
        assert_eq!(rows[0], ["a", "b", "c"]);
        assert_eq!(rows[1], ["x, y", "say \"hi\"", "two\nlines"]);
        assert_eq!(rows.len(), 2);
    }

    #[test]
    fn semicolons_and_tabs() {
        assert_eq!(read("a;b\n1;2")[0], ["a", "b"]);
        assert_eq!(read("a\tb\n1\t2")[1], ["1", "2"]);
        assert_eq!(read("\u{feff}x,y\n1,2")[0], ["x", "y"]);
    }

    #[test]
    fn formulas_are_kept_as_words() {
        assert_eq!(cell("=HYPERLINK(1)"), "'=HYPERLINK(1)");
        assert_eq!(cell("-5"), "-5");
        assert_eq!(cell("a,b"), "\"a,b\"");
        assert_eq!(write(&[vec!["a".into(), "b c".into()]]), "a,b c\r\n");
    }
}
