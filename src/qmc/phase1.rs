use super::data::Term;

fn sort_terms(terms: Vec<Term>) -> Vec<Vec<Term>> {
    let term_len = terms[0].len();
    let mut buckets: Vec<Vec<Term>> = (0..=term_len).map(|_| Vec::new()).collect();

    for term in terms {
        let idx = term.ones().min(term_len);
        buckets[idx].push(term);
    }

    buckets
}

fn eval_list(list: &mut [Vec<Term>]) -> Vec<Term> {

    let mut next_terms: Vec<Term> = Vec::new();
    let mut is_empty = true;

    for g_idx in 0..(list.len().saturating_sub(1)) {
        let (group, next) = list.split_at_mut(g_idx + 1);

        let curr_group = &mut group[g_idx];
        let next_group = &mut next[0];

        for term in curr_group.iter_mut() {
            for cmp_term in next_group.iter_mut() {
                if let Some(combined) = term.combine(cmp_term) {
                    term.mark();
                    cmp_term.mark();
                    if !next_terms.contains(&combined) {
                        next_terms.push(combined);
                    }
                }
            }
        }
    }

    next_terms
}

fn get_prime_implicants(lists: Vec<Vec<Vec<Term>>>) -> Vec<Term> {
    lists
        .into_iter()
        .flatten()
        .flatten()
        .filter(|term| !term.is_marked())
        .collect()
}

pub fn phase_one(terms: Vec<Term>) -> Vec<Term> {
    let mut lists = Vec::new();
    let mut curr_terms = terms;

    while !curr_terms.is_empty() {
        let mut grouped = sort_terms(curr_terms);
        curr_terms = eval_list(&mut grouped);
        lists.push(grouped);
    }

    get_prime_implicants(lists)
}