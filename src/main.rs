mod qmc;

use qmc::minimize;
use qmc::data::Term;
use qmc::parser::parse_terms;

fn main() -> Result<(), String> {
    let terms = parse_terms(&["0001", "0011", "1010", "1110", "1011", "1111"])?;
    let result = minimize(terms);
    println!("Minimized: {result:#?}");
    Ok(())
}
