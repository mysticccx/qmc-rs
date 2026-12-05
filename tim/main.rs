use std::ops::Index;

#[derive(PartialEq,Debug,Eq,Copy,Clone)]
enum Bit{
    Zero,
    One,
    DontCare
}


#[derive(Debug, Clone,Copy,PartialEq, Eq)]
struct Term (
    [Bit; 4]
);
impl Term {
    fn new(x0:u8,x1:u8,x2:u8,x3:u8) -> Self {
        let mut x_0 ;
        let mut x_1 ;
        let mut x_2 ;
        let mut x_3 ;
        match x0 {
            0 =>  x_0 = Bit::Zero,
            1 =>  x_0 = Bit::One,
            _ =>  x_0 = Bit::DontCare,
        }
        match x1 {
            0 =>  x_1 = Bit::Zero,
            1 =>  x_1 = Bit::One,
            _ =>  x_1 = Bit::DontCare,
        }
        match x2 {
            0 =>  x_2 = Bit::Zero,
            1 =>  x_2 = Bit::One,
            _ =>  x_2 = Bit::DontCare,
        }
        match x3 {
            0 =>  x_3 = Bit::Zero,
            1 =>  x_3 = Bit::One,
            _ =>  x_3 = Bit::DontCare,
        }

        Term([x_0,x_1,x_2,x_3])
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
            vec![vec![];5],
        )
    }
    fn insert(&mut self, term: Term) {
        let mut count = 0;

        if term[0] == Bit::One {
            count += 1;
        }
        if term[1] == Bit::One {
            count += 1;
        }
        if term[2] == Bit::One {
            count += 1;
        }
        if term[3] == Bit::One {
            count += 1;
        }

        match count {
            0 => self.0[0].push(term),
            1 => self.0[1].push(term),
            2 => self.0[2].push(term),
            3 => self.0[3].push(term),
            4 => self.0[4].push(term),
            _ => println!("fehlerhafte Gruppe"),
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
    fn remove(&mut self, term_remove: &Term) {
        self.0.retain(|term| term != term_remove);
    }
}

fn check_3of4_same(term1: [Bit; 4], term2: [Bit; 4]) -> Option<usize> {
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

fn transform_list(listprev: List) -> (List,Primimplicants) {
    let mut list_next: List = List::new();
    let mut prims: Primimplicants = Primimplicants::new();
    let mut used_terms: Vec<Term> = vec![];
    for (i, group) in listprev.0.iter().enumerate().take(4) {
        let next_group = &listprev.0[i + 1];
        for term in group {
            let mut used = false;
            for next_term in next_group {
                if let Some(j) = check_3of4_same(term.0,next_term.0) {
                    let mut sum_term = *term;
                    sum_term.0[j as usize] = Bit::DontCare;
                    list_next.insert(sum_term);
                    used = true;
                    used_terms.push(*term);
                    used_terms.push(*next_term);
                }
            }
            if !used {
                prims.insert(*term);
            }
        }
    }
    for element in used_terms {
        prims.remove(&element);
    }
    (list_next,prims)
}

fn main(){
    let term1 = Term::new(0,0,0,1);
    let term2 = Term::new(0,0,1,1);
    let term3 = Term::new(0,1,0,1);
    let term4 = Term::new(1,0,1,0);
    let term5 = Term::new(1,1,0,0);
    let term6 = Term::new(1,0,1,1);
    let term7 = Term::new(1,1,0,1);
    let term8 = Term::new(1,1,1,0);
    let term9 = Term::new(1,1,1,1);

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


}