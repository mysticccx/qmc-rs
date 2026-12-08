use std::collections::HashSet;
use super::data::{ OverlayTable, Term };

impl OverlayTable {

    fn cols (&self) -> usize {
        self.terms.len()
    }

    fn rows (&self) -> usize {
        self.primps.len()
    }

    fn essential_cols (&self) -> Vec<usize> {
        // get only cols with a single primp overlaying them (essential cols)
        if self.cols() == 0 { return Vec::new(); }

        let mut results: Vec<Option<usize>> = vec![None; self.cols()];
        let mut blocked_memo: Vec<bool> = vec![false; self.cols()];
        for (i, &item) in self.table.iter().enumerate() {
            let col = i % self.cols();

            if item {
                if let Some(_) = results[col] {
                    blocked_memo[col] = true; // block
                    results[col] = None;
                } else if ! blocked_memo[col] {
                    results[col] = Some(i);
                }
            }
        }

        results.into_iter().flatten().collect()
    }

    fn cleanup_col (&mut self, idx: usize) {
        let col = idx % self.cols();
        for i in (col..self.table.len()).step_by(self.cols()) {
            if self.table[i] {
                self.table[i] = false;
            }
        }
    }

    fn cleanup_rows_cols (&mut self, idx: usize) {
        let real_idx = idx * self.cols();
        for i in real_idx..(real_idx + self.cols()) {
            if self.table[i] {
                self.cleanup_col(i);
            }
        }
    }

    fn cleanup_row (&mut self, idx: usize) {
        let real_idx = idx * self.cols();
        for i in real_idx..(real_idx + self.cols()) {
            if self.table[i] {
                self.table[i] = false;
            }
        }
    }

    fn cleanup_essential (&mut self, indexes: Vec<usize>) -> Vec<usize> {
        let cols = self.cols();
        let mut seen = std::collections::HashSet::new();

        indexes.iter()
            .map(|&i| i / cols)
            .filter(|&row| seen.insert(row))
            .inspect(|&row| self.cleanup_rows_cols(row))
            .collect()
    }

    fn row_dominance (&self, active_rows: &Vec<bool>) -> Vec<usize> {
        // one row dominates another when it covers the same terms that another row covers PLUS one more
        // remove the dominated row

        let mut to_remove = Vec::new();
        let to_check: Vec<bool> = active_rows.into_iter().filter(|&&x| x == true).map(|x| *x).collect();

        for (row_a, _) in to_check.iter().enumerate() {
            let mut compare = to_check.clone();
            for (row_b, _) in compare.iter().enumerate() {
                if row_a == row_b {
                    continue;
                }
                if self.primps[row_a].literal_count() > self.primps[row_b].literal_count() {
                    continue;
                }

                // TODO optimize this
                // add checking for: whenever b is true, a should also be true
                // !b or (b && a)
            }
        }

        to_remove
    }
}

fn phase_two (terms: Vec<Term>, prime_implicants: Vec<Term>) -> Vec<Term> {
    return  vec![];
}