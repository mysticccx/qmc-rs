pub mod data;
mod phase1;
mod phase2;
pub mod parser;

use data::Term;

pub fn minimize(terms: Vec<Term>) -> Vec<Term> {
    let prime_implicants = phase1::phase_one(terms.clone());
    prime_implicants
    // TO IMPLEMENT phase2::phase_two(terms, prime_implicants)
}