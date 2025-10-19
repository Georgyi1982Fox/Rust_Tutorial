pub mod string_tests {
   pub fn test1() {
     let s1 = "Hello, мир!"; // Статическая (неизменяемая) строка
     let s2 = String::from("манера крутит мир!"); // Динамическая (изменяемая) строка

     println!("{}", s1);
     println!("{}", s2);
   }

   pub fn test2() {
      let s = "Go";
      let first_char = s.chars().next();

      if let Some(char) = first_char {
        println!("First char {}", char);
      }
   }

   pub fn test3(){
      let s = "Hello, world!";
      let substring = &s[1..5];
      println!("{}", substring);
   }

   pub fn test4() {
     let mut s = String::from("Hello мир");
     s.push_str(", манера"); // Добавление строки к существующей
     println!("{}", s);

   }

   pub fn test5() {
     let s = "Привет, мир!";
     let char_count = s.chars().count(); // Количество символов
     let byte_count = s.len(); // Количество байтов
     println!("Char count {}, Byte count {}", char_count, byte_count);
   }

   pub fn test6() {
     let content = "Hello world";   
     if let Some(second_char) = content.chars().nth(3) {
        println!("{}", second_char);
     }
   }

   pub fn test7(st: &str)-> String {
    return st.chars().rev().collect();
    println!("{}", st);
   }
}