use std::str::FromStr;

const TERMLEN: usize = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Bit {
    Zero,
    One,
    DontCare,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Term {
    bits: Vec<Bit>,
    marked: bool,
}

impl From<Vec<Bit>> for Term {
    fn from(bits: Vec<Bit>) -> Self {
        Self { bits, marked: false }
    }
}

impl FromStr for Term {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.len() != TERMLEN {
            return Err(format!("expected {TERMLEN} bits, got {}", s.len()));
        }

        let bits = s
            .bytes()
            .map(|b| match b {
                b'0' => Ok(Bit::Zero),
                b'1' => Ok(Bit::One),
                _ => Err(format!("invalid bit character: {}", b as char)),
            })
            .collect::<Result<Vec<_>, _>>()?;

        Ok(Term::from(bits))
    }
}

impl Term {
    fn ones(&self) -> usize {
        self.bits.iter().filter(|&&b| b == Bit::One).count()
    }

    fn combine(&self, other: &Term) -> Option<Term> {
        if self.bits.len() != other.bits.len() {
            return None;
        }

        let mut diff_count = 0;
        let mut combined = Vec::with_capacity(self.bits.len());

        for (&a, &b) in self.bits.iter().zip(&other.bits) {
            match (a, b) {
                (Bit::DontCare, Bit::DontCare) => combined.push(Bit::DontCare),
                (Bit::DontCare, _) | (_, Bit::DontCare) => return None,
                (x, y) if x == y => combined.push(x),
                _ => {
                    diff_count += 1;
                    if diff_count > 1 {
                        return None;
                    }
                    combined.push(Bit::DontCare);
                }
            }
        }

        (diff_count == 1).then(|| Term::from(combined))
    }

    fn mark(&mut self) {
        self.marked = true;
    }

    fn is_marked(&self) -> bool {
        self.marked
    }
}

fn sort_terms(terms: Vec<Term>) -> Vec<Vec<Term>> {

    let mut buckets: Vec<Vec<Term>> = (0..=TERMLEN).map(|_| Vec::new()).collect();

    for term in terms {
        let idx = term.ones().min(TERMLEN);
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

fn phase_one(terms: Vec<Term>) -> Vec<Term> {
    let mut lists = Vec::new();
    let mut curr_terms = terms;

    while !curr_terms.is_empty() {
        let mut grouped = sort_terms(curr_terms);
        curr_terms = eval_list(&mut grouped);
        lists.push(grouped);
    }

    get_prime_implicants(lists)
}

fn parse_terms(raw_terms: &[&str]) -> Result<Vec<Term>, String> {
    raw_terms.iter().map(|s| s.parse::<Term>()).collect()
}

fn main() -> Result<(),  String> {
    let terms = parse_terms(&["0001", "0011", "1010", "1110", "1011", "1111"])?;
    let prime_implicants = phase_one(terms);
    println!("Results:");
    println!("Prime implicants: {prime_implicants:#?}");
    Ok(())
}
