use std::ops::Index;
//use std::io;

#[derive(PartialEq,Debug,Eq,Clone)]
enum Bit{
    Zero,
    One,
    DontCare
}


#[derive(Debug, Clone,PartialEq, Eq)]
struct Term (
    Vec<Bit>,
);
impl Term {
    fn new(input:Vec<u8>) -> Self {
        let mut value:Bit;
        let mut result:Vec<Bit> = Vec::new();
        for digit in input {
            match digit {
                0 =>  value = Bit::Zero,
                1 =>  value = Bit::One,
                _ =>  value = Bit::DontCare,
            }
            result.push(value);

        }
        Term(result)

    }
    fn len(&self) -> usize {
        self.0.len()
    }
    fn pretty_print(&self) {
        let mut text = String::new();
        for bit in &self.0 {
            match bit {
                Bit::Zero => text.push('0'),
                Bit::One => text.push('1'),
                Bit::DontCare => text.push('_'),
            }
        }
        println!("{}", text);
    }
}
impl<'a> IntoIterator for &'a Term {
    type Item = &'a Bit;
    type IntoIter = std::slice::Iter<'a, Bit>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}
impl Index<usize> for Term {
    type Output = Bit;

    fn index(&self, index: usize) -> &Self::Output {
        &self.0[index]
    }
}

#[derive(Debug)]
struct List (
    Vec<Vec<Term>>,
);

impl List {
    fn new() -> Self {
        List (
            vec![vec![]],
        )
    }
    fn insert(&mut self, term: Term) {
        while self.0.len() <= term.len() {
            self.0.push(vec![]);
        }
        let mut count = 0;
        for bit_digit in &term{
            if *bit_digit == Bit::One {
                count += 1;
            }
        }
        if !self.0[count].contains(&term) {
            self.0[count].push(term);
        }

    }
    fn insert_vec(&mut self, terms: Vec<Term>) {
        for term in terms {
            self.insert(term);
        }
    }
    fn pretty_print(&self) {
        println!("--------------");
        println!("List");
        for (i, group) in self.0.iter().enumerate(){
            println!("Gruppe {i}");
            for term in group {
                term.pretty_print();
            }
        }
    }
    fn empty(&self) -> bool {
        for term in self.0.iter() {
            if term.len() != 0 {
                return false;
            }
        }
        return true;
    }
}
#[derive(Debug, Clone,PartialEq, Eq)]
struct Primimplicants(
    Vec<Term>
);
impl Primimplicants {
    fn new() -> Self {
        Primimplicants(
            vec![]
        )
    }
    fn insert(&mut self, term: Term){
        self.0.push(term);
    }
    fn append_prims(&mut self, prims: Primimplicants) {
        for prim in prims.0 {
            self.insert(prim);
        }
    }
    fn remove_element(&mut self,term: Term) {
            self.0.retain(|item| *item != term);

    }
    fn pretty_print(&self) {
        println!();
        println!("--------------");
        println!("Primimplikanten");
        for term in &self.0 {
            term.pretty_print();
        }
        println!("--------------");
        println!();
    }
    fn len(&self) -> usize {
        self.0.len()
    }
}
#[derive(Debug)]
struct Table {
    content: Vec<Vec<char>>,
    columns: Vec<Term>,
    rows: Vec<Term>,
    essential: Vec<Term>,
}

impl Table {
    fn new(all:Vec<Term>, prims:Primimplicants) -> Self {
        Table {
            content: vec![vec![' '; all.len()]; prims.len()],
            columns: all.clone(),
            rows: prims.0.clone(),
            essential: Vec::new(),
        }

    }
    fn pretty_print(&self) {
        println!("--------------");
        for row in &self.content {
            print!("[");
            for element in row {
                print!(" {} |", element);
            }
            print!("]");
            println!();
            //println!("{:?}",row);
        }
        println!("--------------");
    }
    fn insert(&mut self) {
        println!("Insert all into matrix");
        let mut row_num = 0;
        for prim in self.rows.clone() {
            let positions = pos_in_all(prim,self.columns.clone());
            for position in positions {
                self.content[row_num][position] = 'x';
            }
            row_num += 1;
        }
    }
    fn mark_essential(&mut self){
        println!("Mark essential elements");
        let mut column_counts = vec![vec![]; self.content[0].len()];
        let mut row_num = 0;
        for row in &self.content.clone() {
            let mut element_num = 0;
            for element in row{
                if *element == 'x'{
                    column_counts[element_num].push(row_num);
                }
                element_num += 1;
            }
            row_num += 1;
        }
        for (i,row) in column_counts.into_iter().enumerate() {
            if row.len() == 1{
                self.content[row[0]][i] = 'O';

            }
        }
    }
    fn cleanup(&mut self) {
        println!("Remove all unnecessary rows ans columns");
        let mut safe = vec![];
        //ersetzt jedes x->o in der zeile, wo ein Essenzieller Term drin ist
        let mut row_num = 0;
        for (i,row) in self.content.clone().iter().enumerate() {
            if row.contains(&'O') {
                safe.push(i);
                self.content[row_num].iter_mut().for_each(|x| if *x == 'x' { *x = 'o' });
            }
            row_num += 1;
        }
        //speichert jede Spalte, in der kein O/o ist
        let mut to_delete = vec![];
        for row in safe.clone() {
            for (i,element) in self.content[row].clone().iter().enumerate() {
                if *element == 'O' || *element == 'o'{
                    if !to_delete.contains(&i) {
                        to_delete.push(i);
                    }
                }

            }
        }
        to_delete.sort();

        //kreuzt alle x aus, die von O/o abgedeckt sind
        for (row_num,row) in self.content.clone().iter().enumerate() {
            for (i,element) in row.clone().iter().enumerate() {
                if to_delete.contains(&i) {
                    if *element =='x' {
                        self.content[row_num][i] = '/'
                    }
                }
            }

        }
        //println!("{:?}",to_delete);

        //speichere essenzielle terme
        for term in &safe{
            self.essential.push(self.rows[*term].clone());
        }

        //entferne essenzielle reihen
        for i in safe.iter().rev() {
            self.rows.remove(*i);
            self.content.remove(*i);
        }
        for &i in to_delete.iter().rev() {
            for row in &mut self.content {
                row.remove(i);
            }

            self.columns.remove(i);
        }

    }
    fn row_dominance(&mut self) {
        println!("Execute row dominance");
        let mut dominated = vec![]; //gibt an, welche Zeilenindizes von einer anderen Zeile dominiert werden
        for idx_1 in 0..self.content.len() {
            for idx_2 in (idx_1 + 1)..self.content.len() {
                if let Some(relation) = row_dom(self.content[idx_1].clone(), self.content[idx_2].clone()){
                    if relation[0]==1{
                        dominated.push(idx_1);
                    }
                    if relation[1]==1{
                        dominated.push(idx_2);
                    }

                }

            }
        }
        dominated.sort();
        for idx_remove in dominated.iter().rev() {
            self.content.remove(*idx_remove);
            self.rows.remove(*idx_remove);
        }
    }
    fn col_dominance(&mut self) {
        println!("Execute column dominance");
        let mut dominates = vec![];
        for idx_1 in 0..self.content[0].len() {
            for idx_2 in (idx_1 + 1)..self.content[0].len() {
                let mut vec_a = Vec::new();
                let mut vec_b = Vec::new();
                for row in &self.content {
                    vec_a.push(row[idx_1]);
                }
                for row in &self.content {
                    vec_b.push(row[idx_2]);
                }
                if col_dom(vec_a.clone(), vec_b.clone()){
                    dominates.push(idx_2);
                }
                if col_dom(vec_b, vec_a){
                    dominates.push(idx_1);
                }

            }
        }
        dominates.sort();
        dominates.dedup();
        //println!("{:?}", dominates);
        for idx in dominates.into_iter().rev() {
            self.columns.remove(idx);
            for row in &mut self.content {
                row.remove(idx);
            }
        }
        //println!("Spalten {:?}", self.columns);
        //println!("Zeilen {:?}", self.rows);
    }
    fn append_remaining_prims(&mut self) {
        for term in self.rows.iter_mut() {
            self.essential.push(term.clone());
        }
    }
    fn print_results(&mut self) {
        println!();
        println!("Final Minterms:");
        for term in self.essential.clone().into_iter().rev() {
            term.pretty_print();
        }
    }
}
fn row_dom(row_a:Vec<char>, row_b:Vec<char>) -> Option<[u8; 2]>{
    let mut combined:Vec<char> = vec![' ';row_a.len()];
    for (idx,character) in row_a.iter().enumerate().clone(){
        if *character == 'x'{
            combined[idx] = 'x';
        }
    }
    for (idx,character) in row_b.iter().enumerate().clone(){
        if *character == 'x'{
            combined[idx] = 'x';
        }
    }
    if combined != row_a && combined == row_b {
        //println!("{:?} dominiert {:?}",row_b, row_a );
        return Some([1, 0]);
    }
    if combined != row_b && combined == row_a {
        //println!("{:?} dominiert {:?}",row_a, row_b );
        return Some([0, 1]);
    }
    return None
}

fn col_dom(col_a:Vec<char>, col_b:Vec<char>) -> bool{
    for (idx,character) in col_a.iter().enumerate().clone().clone(){
        if *character == 'x' && !(col_b[idx] == 'x'){
            return false;
        }
    }
    return true;
}
fn prim_meets_term(prim:Term,term:Term)->bool{
    for i in 0..(prim.len()){
        if term[i] == Bit::Zero && prim[i] == Bit::One || term[i] == Bit::One && prim[i] == Bit::Zero {
            return false;
        }
    }
    return true;
}

fn pos_in_all(term: Term,all:Vec<Term>) -> Vec<usize> {
    let mut positions:Vec<usize> = Vec::new();
    for (i, compare_to) in all.iter().enumerate(){
        if prim_meets_term(compare_to.clone(),term.clone()){
            positions.push(i);
        }
    }
    return positions;
}


fn check_1diff_same(term1: Vec<Bit>, term2: Vec<Bit>) -> Option<usize> {
    let mut same = 0;
    let mut different_index = None;

    for i in 0..term1.len() {
        if term1[i] == term2[i] {
            same += 1;
        } else {
            different_index = Some(i as usize);
        }
    }
    if same == term1.len()-1 {
        different_index
    } else {
        None
    }
}


fn transform_list(listprev: &List) -> (List,Primimplicants) {
    let mut list_next: List = List::new();
    //let mut prims: Vec<Term> = Vec::new();
    let mut prims: Primimplicants = Primimplicants::new();
    let mut used_terms: Vec<Term> = vec![];
    for (i, group) in listprev.0.iter().enumerate().take(listprev.0.len()-1) {
        let next_group = &listprev.0[i + 1];
        for term in group {
            let mut used = false;
            for next_term in next_group {
                if let Some(j) = check_1diff_same(term.0.clone(),next_term.0.clone()) {
                    let mut sum_term = term.clone();
                    sum_term.0[j as usize] = Bit::DontCare;
                    list_next.insert(sum_term);
                    used = true;
                    used_terms.push(term.clone());
                    used_terms.push(next_term.clone());
                }
            }
            if !used {
                prims.insert(term.clone());
                //prims.push(term.clone());
            }
        }
    }
    for element in used_terms {
        //prims.retain(|prims| *prims != element);
        prims.remove_element(element);
    }
    (list_next,prims)
}

fn calculate_prims_full(termlist: Vec<Term>) {
    let mut primimplikanten :Primimplicants = Primimplicants::new();
    let mut current_list:List = List::new();
    current_list.insert_vec(termlist.clone());
    while !current_list.empty() {
        current_list.pretty_print();
        let (result_list,prims) = transform_list(&current_list);
        current_list = result_list;
        primimplikanten.append_prims(prims);
    }
    primimplikanten.pretty_print();

    let mut tabelle = Table::new(termlist.clone(),primimplikanten.clone());
    tabelle.insert();
    tabelle.pretty_print();
    tabelle.mark_essential();
    tabelle.pretty_print();
    tabelle.cleanup();
    tabelle.pretty_print();
    //println!("{:?}",tabelle.rows);
    //println!("{:?}",tabelle.columns);
    //println!("current essential: {:?}",tabelle.essential);
    tabelle.row_dominance();
    tabelle.pretty_print();
    tabelle.col_dominance();
    tabelle.pretty_print();
    tabelle.append_remaining_prims();
    tabelle.print_results()

}


fn main(){
    let term1 = Term::new(vec![0,0,0,1]);
    let term2 = Term::new(vec![0,0,1,1]);
    let term3 = Term::new(vec![0,1,0,1]);
    let term4 = Term::new(vec![1,0,1,0]);
    let term5 = Term::new(vec![1,0,1,1]);
    let term6 = Term::new(vec![1,1,0,0]);
    let term7 = Term::new(vec![1,1,0,1]);
    let term8 = Term::new(vec![1,1,1,0]);
    let term9 = Term::new(vec![1,1,1,1]);

    let all_terms = vec![term1,term2,term3,term4,term5,term6,term7,term8,term9,];
    calculate_prims_full(all_terms);



}