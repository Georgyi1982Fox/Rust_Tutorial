pub fn largest<T: PartialOrd>(a: T, b: T) -> T {
    if a > b {
        a
    } else {
        b
    }
}


pub fn generic_1() {
    let x = 10;
    let y = 20;
    println!("Наибольшее: {}", largest(x, y));

    let a = 3.14;
    let b = 2.71;
    println!("Наибольшее: {}", largest(a, b));
}


struct Point<T: PartialOrd> {
   x: T,
   y: T     
}

impl <T: PartialOrd> Point<T> {
    fn x(&self) -> &T {
        &self.x
    }

    fn y(&self) -> &T {
        &self.y
    }

    fn longest(&self) -> bool {
       &self.x > &self.y 
    }

    fn new(x: T, y: T) -> Self {
      Self { x, y}  
    }
}

pub fn point_create() {
   let point = Point::new(7, 9);  
   println!("{}, {}", point.x, point.y)
}

pub fn print_debug<T: std::fmt::Debug>(val: T) {
    println!("{:?}", val);
}

pub fn print_and_compare <T: std::fmt::Debug + PartialOrd>(a: T, b: T) {
   println!("a = {:?}, b = {:?}", a, b);
    if a > b {
        println!("a больше b");
    } else {
        println!("a меньше или равно b");
    }     
}

pub fn print_and_compare2<T>(a: T, b: T) 
where 
   T: std::fmt::Debug + PartialOrd {
   println!("a = {:?}, b = {:?}", a, b);
    if a > b {
        println!("a больше b");
    } else {
        println!("a меньше или равно b");
    }     
}

pub fn complex_function<T, U>(t: T, u: U)
where
    T: std::fmt::Debug + Clone,
    U: std::fmt::Display,
{
    println!("t: {:?}, u: {}", t.clone(), u);
}

struct Counter {
    count: i32,
}

impl Iterator for Counter {
    type Item = i32;

    fn next(&mut self) -> Option<Self::Item> {
        if self.count < 5 {
            self.count += 1;
            Some(self.count)
        } else {
            None
        }
    }
}


///##################
fn longest<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() { x } else { y }
}

pub fn checked_longest() {
    let s1 = "hello";
    let s2 = "world";

    let result = longest(s1, s2);
    println!("Самая длинная строка: {}", result);

//     let a1 = s1;
//     let a2 = s2;

    println!("Самая длинная строка: {}", s1);

}

fn combine<T: std::fmt::Display, U: std::fmt::Display>(a: T, b: U) {
    println!("{} - {}", a, b);
}

pub fn combine_checked() {
    combine(10, "items");
    combine("Count", 42);
}

pub fn average<I, T>(iter: I) -> f64
where
    I: IntoIterator<Item = T>,
    T: Into<f64> + Copy,{
    let mut sum = 0.0;  
    let mut count = 0;  
      
    for item in iter {  
        sum += item.into();  
        count += 1;  
    }  
      
    let res = sum / 2 as f64;
    print!("{}", res);
    return res;
    }

pub fn checked_average() -> f64 {
    let mut list:Vec<f64> = Vec::new();
    list.push(1.into());
    list.push(2.into());
    list.push(3.into());
    list.push(4.into());
    return average(list);
}

struct Stack<T> {
    data: Vec<T>,    
}

impl <T> Stack<T> {

    fn new() -> Self {
        Stack { data: Vec::new() }
    }

    fn push(&mut self, value: T) {
         self.data.push(value); 
    }

     fn pop(&mut self) -> Option<T> {  
        self.data.pop()  
    } 

    fn is_empty(&self) -> bool {  
        self.data.is_empty()  
    }  
}

pub fn checked_stack() {
        
}
