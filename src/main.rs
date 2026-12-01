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

    fn mark (&mut self) {
        self.marked = true;
    }

    fn is_marked(&self) -> bool {
        self.marked
    }
}

fn init_list (list: &mut Vec<Vec<Term>>) {
    for _ in 0..TERMLEN {
        list.push(Vec::new());
    }
}

fn sort_terms (terms: &Vec<Term>) -> Vec<Vec<Term>> {

    let mut list: Vec<Vec<Term>> = Vec::new();
    init_list(&mut list);

    for term in terms {
        list[term.ones() - 1].push(Term::from(term.bits.clone()));
    }

    list
}

fn eval_list (list: &mut Vec<Vec<Term>>) -> Vec<Term> {

    let mut new_terms: Vec<Term> = Vec::new();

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
                }
            }
        }
    }

    new_terms
}

fn main() {
    let terms = vec![Term::from(vec![Bit::TRUE, Bit::FALSE, Bit::TRUE, Bit::FALSE]), Term::from(vec![Bit::FALSE, Bit::FALSE, Bit::TRUE, Bit::FALSE])];
    let mut list = sort_terms(&terms);
    let new_terms = eval_list(&mut list);
    println!("{:?}", new_terms);
}
