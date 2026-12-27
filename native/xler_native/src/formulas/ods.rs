// OpenFormula encloses a reference in brackets and separates sheet and
// address with a dot. An empty sheet name means the current sheet.
fn endpoint(text: &str) -> Option<(&str, &str)> {
    let (sheet, address) = text.rsplit_once('.')?;
    Some((sheet.trim_start_matches('$'), address))
}

fn reference(text: &str) -> Option<String> {
    let (start, end) = match text.split_once(':') {
        Some((start, end)) => (start, Some(endpoint(end)?)),
        None => (text, None),
    };
    let (sheet, address) = endpoint(start)?;
    if text.contains('#') || address.is_empty() {
        return None;
    }
    let mut result = if sheet.is_empty() {
        address.to_owned()
    } else {
        format!("{sheet}!{address}")
    };
    if let Some((other_sheet, last)) = end {
        if (!other_sheet.is_empty() && other_sheet != sheet) || last.is_empty() {
            return None;
        }
        result.push(':');
        result.push_str(last);
    }
    Some(result)
}

pub(super) fn translate(text: &str) -> String {
    let body = text
        .strip_prefix("of:=")
        .or_else(|| text.strip_prefix("oooc:="))
        .or_else(|| text.strip_prefix('='))
        .unwrap_or(text);
    let mut result = String::from("=");
    let mut quoted = false;
    let mut chars = body.chars();
    while let Some(ch) = chars.next() {
        match ch {
            '"' => {
                // Doubled quotes toggle twice, leaving the string open.
                quoted = !quoted;
                result.push(ch);
            }
            ';' if !quoted => result.push(','),
            '|' if !quoted => result.push(';'),
            '[' if !quoted => {
                let Some((token, rest)) = chars.as_str().split_once(']') else {
                    return "=#REF!".into();
                };
                match reference(token) {
                    Some(value) => result.push_str(&value),
                    None => result.push_str("#REF!"),
                }
                chars = rest.chars();
            }
            _ => result.push(ch),
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::translate;

    #[test]
    fn converts_ranges_and_absolute_sheet_references() {
        assert_eq!(
            translate("of:=SUM([.$A1:.B$2];[$'Q.1 data'.$C$1:$'Q.1 data'.D2])"),
            "=SUM($A1:B$2,'Q.1 data'!$C$1:D2)"
        );
        assert_eq!(translate("oooc:=[Data.A1]+[.B1]"), "=Data!A1+B1");
        assert_eq!(translate("=SUM({1;2|3;4})"), "=SUM({1,2;3,4})");
    }

    #[test]
    fn preserves_quoted_text_and_escaped_quotes() {
        assert_eq!(
            translate(r#"of:=IF([.A1];"a"";[.A1]|";"β")"#),
            r#"=IF(A1,"a"";[.A1]|","β")"#
        );
    }

    #[test]
    fn invalid_or_external_references_are_not_local_cells() {
        assert_eq!(translate("of:=[.A1"), "=#REF!");
        assert_eq!(translate("of:=['file:///data.ods'#$Sheet1.A1]"), "=#REF!");
        assert_eq!(translate("of:=[Data.A1:Other.B2]"), "=#REF!");
    }
}
