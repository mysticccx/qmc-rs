use std::str::FromStr;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bit {
    Zero,
    One,
    DontCare,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Term {
    pub bits: Vec<Bit>,
    pub marked: bool,
}

impl FromStr for Term {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {

        if s.is_empty() {
            return Err("term cannot be empty".to_string());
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

impl From<Vec<Bit>> for Term {
    fn from(bits: Vec<Bit>) -> Self {
        Self { bits, marked: false }
    }
}


impl Term {
    pub fn ones(&self) -> usize {
        self.bits.iter().filter(|&&b| b == Bit::One).count()
    }

    pub fn covers(&self, other: &Term) -> bool {
        if self.bits.len() != other.bits.len() {
            return false;
        }

        for (&a, &b) in self.bits.iter().zip(&other.bits) {
            match (a, b) {
                (Bit::One, Bit::One) => continue,
                (Bit::Zero, Bit::Zero) => continue,
                (Bit::DontCare, _) => continue,
                _ => return false
            }
        }

        return true;
    }

    pub fn combine(&self, other: &Term) -> Option<Term> {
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

    pub fn mark(&mut self) {
        self.marked = true;
    }

    pub fn is_marked(&self) -> bool {
        self.marked
    }

    pub fn len (&self) -> usize {
        self.bits.len()
    }

    pub fn literal_count (&self) -> usize {
        self.bits.iter().filter(|&&b| b == Bit::One || b == Bit:: Zero).count()
    }
}

pub struct OverlayTable {
    pub table: Vec<bool>,
    pub terms: Vec<Term>,
    pub primps: Vec<Term>,
    pub coreimps: Vec<Term>,
}

impl OverlayTable {
    pub fn from (terms: Vec<Term>, primps: Vec<Term>) -> Self {
        let width = terms.len();
        let height = primps.len();
        let mut table: Vec<bool> = Vec::with_capacity(width * height);

        for pimpl in &primps {
            for t in &terms {
                if pimpl.covers(t) {
                    table.push(true);
                } else {
                    table.push(false);
                }
            }
        }

        Self {
            table,
            terms,
            primps,
            coreimps: Vec::new()
        }
    }
}