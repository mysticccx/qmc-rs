use std::ops::Index;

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
        while self.0.len() < term.len() {
            self.0.push(vec![]);
        }
        let mut count = 0;
        for bit_digit in &term{
            if *bit_digit == Bit::One {
                count += 1;
            }
        }
        println!("{:?} in {:?}", term, self);
        self.0[count].push(term);

    }
    fn len(&self) -> usize {
        self.0.len()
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
                println!("{:?}",term);
            }
        }
    }
}
#[derive(Debug)]
struct Primimplicants(
    Vec<Term>,
);
impl Primimplicants {
    fn new() -> Self {
        Primimplicants(vec![])
    }
    fn insert(&mut self, term: Term) {
        if !self.0.contains(&term) {
            self.0.push(term);
        }
    }
    fn insert_vec(&mut self, terms: Vec<Term>) {
        for term in terms {
            self.insert(term);
        }
    }
    fn remove(&mut self, term_remove: &Term) {
        self.0.retain(|term| term != term_remove);
    }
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

fn transform_list(listprev: &List) -> (List,Vec<Term>) {
    let mut list_next: List = List::new();
    let mut prims: Vec<Term> = Vec::new();
    let mut used_terms: Vec<Term> = vec![];
    for (i, group) in listprev.0.iter().enumerate().take(4) {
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
                prims.push(term.clone());
            }
        }
    }
    for element in used_terms {
        prims.retain(|prims| *prims != element);
    }
    (list_next,prims)
}

fn calculate_term_full(termlist: Vec<Term>){
    let mut primimplikanten :Vec<Term> = vec![];
    let mut current_list:List = List::new();
    current_list.insert_vec(termlist);
    while current_list.len() > 0 {
        let (current_list,prims) = transform_list(&current_list);
        for implicant in prims{
            primimplikanten.push(implicant);
        }
    }
    println!("{:?}", primimplikanten);

}


fn main(){
    let term1 = Term::new(vec![0,0,0,1]);
    let term2 = Term::new(vec![0,0,1,1]);
    let term3 = Term::new(vec![0,1,0,1]);
    let term4 = Term::new(vec![1,0,1,0]);
    let term5 = Term::new(vec![1,1,0,0]);
    let term6 = Term::new(vec![1,0,1,1]);
    let term7 = Term::new(vec![1,1,0,1]);
    let term8 = Term::new(vec![1,1,1,0]);
    let term9 = Term::new(vec![1,1,1,1]);

    let all_terms = vec![term1,term2,term3,term4,term5,term6,term7,term8,term9,];
    calculate_term_full(all_terms);

/*
    let mut list1 = List::new();
    list1.insert(term1);
    list1.insert(term2);
    list1.insert(term3);
    list1.insert(term4);
    list1.insert(term5);
    list1.insert(term6);
    list1.insert(term7);
    list1.insert(term8);
    list1.insert(term9);

    list1.pretty_print();
    //println!("{:?}", list1);


    let (list2,prim1) = transform_list(list1);
    list2.pretty_print();
    let (list3,prim2) = transform_list(list2);
    list3.pretty_print();
    let (list4,prim3) = transform_list(list3);
    list4.pretty_print();
    println!("-------");
    println!("Prims");
    println!("{:?}",prim1);
    println!("{:?}",prim2);
    println!("{:?}",prim3);

*/
}