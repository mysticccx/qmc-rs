use super::data::Term;

pub fn parse_terms(raw_terms: &[&str]) -> Result<Vec<Term>, String> {
    let mut iter = raw_terms.iter();
    
    let Some(&first_raw) = iter.next() else {
        return Ok(Vec::new());
    };

    let first_term = first_raw.parse::<Term>()?;
    let expected_len = first_term.len();

    let mut terms = Vec::with_capacity(raw_terms.len());
    terms.push(first_term);

    for (idx, &raw) in iter.enumerate() {
        let term = raw.parse::<Term>()?;
        if term.len() != expected_len {
            return Err(format!(
                "term at index {} ('{}') has length {}, expected {}",
                idx + 1,
                raw,
                term.len(),
                expected_len
            ));
        }
        terms.push(term);
    }

    Ok(terms)
}