pub fn sample_1(){
    let b = Box::new(2);
    let y = &b;
    println!("{}", *y);
}

pub fn sample_2(){
    let b = Box::new(2);
    println!("{}", *b);
}

#[derive(Debug)]
enum Message {
    Quit(i32, Box<Message>),
    Move { x: i32, y: i32 },
    Write(String),
    ChangeColor(i32, i32, i32),
    Nil,
}

pub fn sample_3() {
    let b = Message::Quit(5, Box::new(Message::Quit(4, Box::new(Message::Nil))));
    println!("{:?}", b);
}

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> MyBox<T> {
        MyBox(x)
    }
}

use std::{ops::Deref, rc::Rc};

impl<T> Deref for MyBox<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}


// Rc<>
pub fn rc_1() {
  let a = Rc::new(String::from("Shared data"));
//let b = a;
//let c = b;
  println!("{}", Rc::strong_count(&a));

  let d = Rc::clone(&a);
  let e = Rc::clone(&a);

  println!("{}", Rc::strong_count(&e));

}

pub fn rc_2() {
   let mut list: Vec<i32> = vec![];
   list.push(1);
   list.push(2);
   list.push(2);

//    let a = Rc::new(&list);
//    let d = Rc::clone(&a);
//    let e = Rc::clone(&a);

   let sum = list.iter().sum::<i32>(); 

   let a2 = Rc::new(sum);
   let d2 = Rc::clone(&a2);

   println!("{}, {}", d2, a2);

}

//Arc

use std::sync::Arc;
use std::thread;

pub fn arc_1() {
    let shared_data = Arc::new(String::from("Shared across threads"));

    let data1 = Arc::clone(&shared_data);
    let data2 = Arc::clone(&shared_data);

    let handle1 = thread::spawn(move || {
        println!("Данные из потока 1: {}", data1);
    });

    let handle2 = thread::spawn(move || {
        
        println!("Данные из потока 2: {}", data2);
    });

    handle1.join().unwrap();
    handle2.join().unwrap();
}


// Interior mutibility
use std::cell::Cell;
struct Counter {
    count: Cell<i32>,
}

impl Counter {
   pub fn increment(&self) {
    let current = self.count.get();
    self.count.set(current + 1);
   } 
}
pub fn cell_1 () {
    let c = Counter {
        count: Cell::new(0)
    };
    c.increment();
    c.increment();
    println!("Счётчик: {}", c.count.get()); // 2
}


//RefCell
use std::cell::RefCell;
struct MyStruct {
    data: RefCell<String>,
}
impl MyStruct {
    fn update(&self, newData: &str) {
        self.data.borrow_mut().push_str(&newData);
    }
}

pub fn ref_1() {
    let s = MyStruct {
        data: RefCell::new(String::from("Hello"))
    };
    s.update(", World!");
    s.update(", fuck");

    println!("Result: {}", s.data.borrow());
}

////////


struct Cacher {
    cache: RefCell<Option<i32>>,
}

impl Cacher {
    fn new() -> Self {
        Self { cache: RefCell::new(None) }
    }

    fn calculate(&self) -> i32 {
        if let Some(val) = *self.cache.borrow() {
            println!("Кешировано!");
            val
        } else {
            let result = 42; // допустим, сложное вычисление
            *self.cache.borrow_mut() = Some(result);
            result
        }
    }
}
pub fn casher_impl()  {
    let cacher = Cacher::new();
    let res = cacher.calculate();
    print!("{}", res)
}
