#[derive(Debug)]
struct Point {
    x: i32,
    y: i32,
}

pub fn struct1() {
    let p = Point { x: 10, y: 20 };
    println!("{:?}", p);
}

////

#[derive(Debug)]
struct User {
    username: String,
    email: String,
    active: bool,
}
pub fn struct_2() {
let user1 = User {
    username: String::from("Alice"),
    email: String::from("alice@example.com"),
    active: true,
};

let user2 = User {
    email: String::from("bob@example.com"),
    ..user1
};
println!("{:?}", user2)
}

enum Event {
    Click,
    Move { x: i32, y: i32 },
    KeyPress(char),
}

enum Color {
    Red,
    Green,
    Blue,
}

enum Message {
    Quit,
    ChangeColor(i32, i32, i32),
    Move { x: i32, y: i32 },
    Write(String),
}

pub fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Выход"),
        Message::Move { x, y } => println!("Двигаемся в точку ({}, {})", x, y),
        Message::ChangeColor(r, g, b) => println!("Меняем цвет на RGB({}, {}, {})", r, g, b),
        Message::Write(text) => println!("Сообщение: {}", text),
    }
}

pub fn checked_message() {
     process_message(Message::Move { x: 5, y: 10 });   
}

pub fn process_message2(msg: Message) {
     if let Message::Write(text) = msg {
     println!("Текст: {}", text);
}
   
}

pub fn checked_message2() {
     process_message(Message::Write(String::from("go")));   
}

//################

union MyUnion {
    f1: u32,
    f2: f32,
}

pub fn union_1() {
    let u = MyUnion { f1: 42};
    unsafe {
        println!("f1 = {}", u.f1);
    }
}

union IntOrFloat {
    i: i32,
    f: f32,
}
/*
В Rust union — это особая конструкция, похожая на struct, 
но с важным отличием: все поля разделяют одну и ту же область памяти. 
В каждый момент времени в union может быть «активным» только одно поле.
 */
//Это демонстрирует, что можно хранить либо целое, либо число с плавающей точкой, но не одновременно оба.
pub fn union_2() {
    let u = IntOrFloat { i: 123 };
    unsafe {
        println!("Как i32: {}", u.i);
    }

    let u = IntOrFloat { f: 3.14 };
    unsafe {
        println!("Как f32: {}", u.f);
    }
}