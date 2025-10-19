trait Describable {
    fn describe(&self);    
}

struct Book {
    title: String,
    author: String,    
}

struct Movie {
    name: String,
    year: u16,
}
impl Describable for Movie {
    fn describe(&self) {
        println!("Movie: {}, year {}", self.name, self.year)
    }
}

impl Describable for Book {
     fn describe(&self) {
        println!("Book: '{}' of author {}", self.title, self.author)
     }   
}


pub fn trait_1() {
    let book = Book {
        title: String::from("Fuck"), 
        author: String::from("Georgyi")
    };
    let book2 = Book {
        title: String::from("Fuck"), 
        author: String::from("Ann")
    };
    let movie: Movie = Movie {
        name: String::from("Gone"),
        year: 1990,
    };
//  book.describe();
//  book2.describe();
//  movie.describe();

 print_description(&movie);
}


fn print_description<T: Describable>(item: &T) {
   item.describe();
}

pub fn show_and_compare<T: std::fmt::Debug + PartialOrd>(a: T, b: T) {
 println!("a = {:?}, b = {:?}", a, b);
    if a > b {
        println!("a больше b");
    } else {
        println!("a меньше или равно b");
    }
}

pub fn complex_function<T, U>(a: T, b: U) 
    where 
       T: Describable + Clone,
       U: std::fmt::Debug, {

         println!("a: {:?}, b: {:?}", a.describe(), b);

    }


//Ассоциированные функции (не методы)
trait Creator {
    fn new(name: &str) -> Self;
}

struct User {
    name: String,
}

impl Creator for User {
    fn new(name: &str) -> Self {
        Self { name: name.to_string() }
    }
}
//new — ассоциированная функция трейта Creator, а не метод.
//Её вызывают через Тип::new(...).
pub fn assoc_test_1() {
   // let user = User{name: "Georgyi".to_string()};
   let user = User::new("Georgyi");
}

//Смешивание методов и ассоциированных функций
trait Info {
    fn author() -> String {
        String::from("Неизвестный автор")
    }
    fn show(&self);
}

struct Article {
    title: String,
}

impl Info for Article {
    fn show(&self) {
         println!("Статья: {}", self.title);
    }  
}

pub fn assoc_test_2() {
     println!("Автор: {}", Article::author());
     let a = Article { title: String::from("Ржавчина") };
     a.show();
}

/*
Ассоциированные типы: что это и зачем нужны
Ассоциированные типы — это способ связать тип с трейтом, 
позволяя конкретным реализациям трейта определять, что это за тип. 
Это упрощает generic-код и делает интерфейсы чище.
 */

trait Iterator {
    type Item;

    fn next(&mut self) -> Option<Self::Item>;
} 

trait Container {
    type Item;

    fn add(&mut self, item: Self::Item);
    fn remove(&mut self) -> Option<Self::Item>;
}

struct IntContainer {
    items: Vec<i32>,
}
struct StringContainer {
    items: Vec<String>,
}

impl Container for IntContainer {
    type Item = i32;

    fn add(&mut self, item: i32) {
        self.items.push(item);
    }

    fn remove(&mut self) -> Option<i32> {
        return self.items.pop();
    } 
}
impl Container for StringContainer {
    type Item = String;

    fn add(&mut self, item: String) {
        self.items.push(item);
    }

    fn remove(&mut self) -> Option<String> {
        return self.items.pop();
    }   
}

fn assoc_types_test<T, U>(mut item: T) 
  where
    T: Container<Item = U>,
{

     let mut list = vec![1, 2];
    // let a = IntContainer {items: list};
    // item.add(9);
    // item.remove();
    item.remove();
    print!("go")
   
}

pub fn assoc_types_test_1() {
    let mut list = vec![1, 2];
    let a = IntContainer {items: list};

    let mut list2: Vec<String> = Vec::new();
    list2.push("k".to_string());


    let mut b = StringContainer {items: list2};
    b.add("u".to_string());


    assoc_types_test(a);
    assoc_types_test(b);
}


//Ассоциированные константы
trait Shape {
    const SIDES: u32;

    fn area(&self) -> f64;
}

struct Square {
    size: f64,
}

impl Shape for Square {
    const SIDES: u32 = 4;

    fn area(&self) -> f64 {
        self.size * self.size
    }
}

////////////

#[derive(Debug, Clone, PartialEq)]
struct Point {
    x: i32,
    y: i32,
}

fn main() {
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1.clone();
    println!("{:?}", p2);
    println!("Равны? {}", p1 == p2);
}

use std::fmt::{self, Display};

struct Circle {
    radius: f64,
}

impl fmt::Display for Circle {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Круг радиусом {:.1}", self.radius)
    }
}

pub fn simple_test() {
    let c = Circle { radius: 3.5 };
    println!("{}", c);
}

/*

Статическая vs динамическая диспетчеризация
В Rust вызов методов по умолчанию статический: компилятор знает, 
какой метод вызывать во время компиляции (монорефикация). Это быстро, 
но иногда хочется гибкости — чтобы тип выбирался во время выполнения.
Тогда используется динамическая диспетчеризация — вызов метода через «указатель на объект» (vtable).

*/

trait Shape2 {
    fn area(&self) -> f64;
}

struct Circle2 {
    radius: f64,
}

impl Shape2 for Circle2 {
    fn area(&self) -> f64 {
        3.14 * self.radius * self.radius
    }
}

struct Square2 {
    size: f64,
}

impl Shape2 for Square2 {
    fn area(&self) -> f64 {
        self.size * self.size
    }
}

pub fn print_area(shape: &dyn Shape2) {
    println!("Площадь: {}", shape.area());
}

pub fn print_area_2<T: Shape2>(item: T) {
    println!("Площадь: {}", item.area());
}

pub fn shape_implementer() {
    let c = Circle2 { radius: 2.0};
    let s = Square2 {size: 3.0};
    print_area(&c);
    print_area(&s);
    c.fuck();
}



pub fn shape_implementer2() {
    let c = Circle2 { radius: 2.0};
    let s = Square2 {size: 3.0};
    print_area_2(c);
    print_area_2(s);
}


// blanket-реализация
/*
Это особая форма impl, 
когда вы реализуете трейт 
сразу для всех типов, 
которые удовлетворяют определённым условиям. Например:
 */
trait MyTrait {
    fn hello(&self);
}

trait MyTrait2 {
    fn fuck(&self) -> u16;
}

impl<T: Display> MyTrait for T {
    fn hello(&self) {
        println!("Hello, {}!", self);
    }
}

impl <T: Shape2>  MyTrait2 for T{
    fn fuck(&self) -> u16{
        return 2;
    }
}

pub fn blanket_trait_sample() {
    let name = "Alice";
    name.hello();
}

//Задача «Сортировка точек» — полное решение с тестами

use std::cmp::Ordering;
use std::io::{self, Read};

#[derive(Debug, Copy, Clone)]
struct Point2 {
    x: i64,
    y: i64,
}
impl Point2 {
  #[inline]  
  fn eq(self) -> i128 {
    let x = self.x as i128;
    let y = self.y as i128;
    x * x + y * y
  }   
}

impl PartialEq for Point2 {
    fn eq(&self, other: &Self) -> bool {
        self.x == other.x && self.y == other.y
    }
}

impl Eq for Point2 {
}

impl PartialOrd for Point2 {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Point2 {
    fn cmp(&self, other: &Self) -> Ordering {
        match self.cmp(&other) {
            Ordering::Equal => match self.x.cmp(&other.x) {
                Ordering::Equal => self.y.cmp(&other.y),
                ord => ord,
            },
            ord => ord,
        }
    }
}

pub fn sorting_of_dots() -> io::Result<()> {
    // читаем stdin целиком → строка
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;
    let mut it: std::str::SplitWhitespace<'_> = input.split_whitespace();

    let n: usize = it.next().unwrap().parse().unwrap();
    let mut pts = Vec::with_capacity(n);

    for _ in 0..n {
        let x: i64 = it.next().unwrap().parse().unwrap();
        let y: i64 = it.next().unwrap().parse().unwrap();
        pts.push(Point2 { x, y });
    }
    pts.sort();

    
    let mut out = String::with_capacity(n * 22);
    for p in pts {
        out.push_str(&format!("{} {}\n", p.x, p.y));
    }
    print!("{out}");
    Ok(())
}














