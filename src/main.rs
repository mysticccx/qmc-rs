const TERMLEN: u8 = 4;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Bit {
    DC,
    TRUE,
    FALSE,
}

#[derive(Debug)]
struct Term {
    bits: Vec<Bit>,
    marked: bool,
}

impl Term {
    fn from (bits: Vec<Bit>) -> Self {
        Term {
            bits,
            marked: false
        }
    }

    fn from_str (val: &str) -> Self {
        let mut bits: Vec<Bit> = Vec::new();
        let bytes = val.as_bytes();
        for byte in bytes {
            if *byte == b'0' {
                bits.push(Bit::FALSE);
            } else if *byte == b'1' {
                bits.push(Bit::TRUE);
            }
        }

        Term {
            bits,
            marked: false
        }
    }

    fn from_str_vec(term_strings: Vec<&str>) -> Vec<Self> {
        let mut terms: Vec<Term> = Vec::new();
        for term in term_strings {
            terms.push(Term::from_str(term));
        }

        terms
    }

    fn ones (&self) -> usize {
        let mut count: usize = 0;
        for bit in &self.bits {
            if let Bit::TRUE = bit {
                count += 1;
            }
        }

        count
    }

    fn simple_consenus (&self, t: &Term) -> Option<Term> {
        let mut new_bits: Vec<Bit> = Vec::new();
        let mut found_consenus = false;
        for i in 0..self.bits.len() {
            if (self.bits[i] == Bit::FALSE && t.bits[i] == Bit::TRUE) || (self.bits[i] == Bit::TRUE && t.bits[i] == Bit::FALSE) {
                if found_consenus {
                    return None;
                } else {
                    found_consenus = true;
                    new_bits.push(Bit::DC);
                }
            } else {
                new_bits.push(self.bits[i]);
            }
        }

        Some(Term::from(new_bits))
    }

    fn mark(&mut self) {
        self.marked = true;
    }

    fn is_marked(&self) -> bool {
        self.marked
    }
}

fn init_list(list: &mut Vec<Vec<Term>>) {
    for _ in 0..=TERMLEN {
        list.push(Vec::new());
    }
}

fn sort_terms(terms: &Vec<Term>) -> Vec<Vec<Term>> {

    let mut list: Vec<Vec<Term>> = Vec::new();
    init_list(&mut list);

    for term in terms {
        list[term.ones()].push(Term::from(term.bits.clone()));
    }

    list
}

fn eval_list(list: &mut Vec<Vec<Term>>) -> (Vec<Term>, bool) {

    let mut new_terms: Vec<Term> = Vec::new();
    let mut is_empty = true;

    for g_idx in 0..(list.len().saturating_sub(1)) {
        let (group, next) = list.split_at_mut(g_idx + 1);

        let curr_group = &mut group[g_idx];
        let next_group = &mut next[0];

        for term in curr_group.iter_mut() {
            for cmp_term in next_group.iter_mut() {
                if let Some(new_term) = term.simple_consenus(cmp_term) {
                    term.mark();
                    cmp_term.mark();
                    new_terms.push(new_term);
                    is_empty = false;
                }
            }
        }
    }

    (new_terms, is_empty)
}

fn get_prime_implicants(lists: Vec<Vec<Vec<Term>>>) -> Vec<Term> {
    let mut prime_implicants: Vec<Term> = Vec::new();
    for list in lists {
        for group in list {
            for el in group {
                if !el.is_marked() {
                    prime_implicants.push(el);
                }
            }
        }
    }

    prime_implicants
}

fn phase_one(terms: Vec<Term>) -> Vec<Term> {
    let mut lists: Vec<Vec<Vec<Term>>> = Vec::new();

    let mut curr_terms = terms;

    loop {
        let mut new_list = sort_terms(&curr_terms);
        let (new_terms, is_empty) = eval_list(&mut new_list);

        lists.push(new_list);
        if is_empty {
            break;
        }
        curr_terms = new_terms;

    }

    get_prime_implicants(lists)
}

fn main() {
    let terms = Term::from_str_vec(vec!["0001", "0011", "1010", "1110", "1011", "1111"]);
    let prime_implicants = phase_one(terms);
    println!("{:?}", prime_implicants);
}
