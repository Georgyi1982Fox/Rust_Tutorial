use std::num::ParseIntError;

pub fn option_1() {
    let present = Some(5);
    
    let absent: Option<i32> = None;   
 

    println!("{:?},{:?}", present, absent);
}

pub fn option_2() {
    let mayby_name = Some("Alice");
    println!("{}", mayby_name.is_some());
    println!("{}", mayby_name.is_none())
}

pub fn option_3() {
    let mayby_num = Some(43);
    match mayby_num {
       Some(val) => println!("{}", val),
       None => println!("Nothing")
    } 
}

pub fn option_4() {
    let mayby_name = Some("Go");
    if let Some(text) = mayby_name {
        println!("{}", text)
    } else {
        println!("Empty")
    }
}

pub fn option_5() {
    let mayby = Some("42");
    let parsed = mayby.and_then(|s| s.parse::<i32>().ok());
    println!("{:?}", parsed);
}

pub fn option_6() {
     let data = [1,2,3];
     let mayby = data.get(10);

     match mayby {
        Some(val) => println!("{}", val),
        None => println!("Нет элемента"),
     }
    // print!("{:?}", mayby)
}

pub fn find_first_vowel(s: &str) -> Option<char> {
      for c in s.chars() {
        if "aeiouAEIOU".contains(c) {
            return Some(c);
        }
      } 
      None
}


pub fn find_first_vowel_resolver() {
    let word1 = "hello";
    match find_first_vowel(word1) {
        Some(vowel) => println!("First vowel in '{}': {}", word1, vowel),
        None => println!("No vowel found in '{}'", word1),
    }
}

pub fn parse_number(s: &str) -> Result<i32, ParseIntError> {
    s.parse::<i32>()
}

pub fn parse_number_resolver() {
     let num_str1 = "123";
    match parse_number(num_str1) {
        Ok(num) => println!("Successfully parsed '{}' to {}", num_str1, num),
        Err(e) => println!("Error parsing '{}': {}", num_str1, e),
    }   
}

pub fn checked_division(divided: i32, divisor: i32) -> Option<i32> {
     if divisor == 0 {
        println!("invalid devisor {}", divisor);
        None
      } else {
        // Result is wrapped in a `Some` variant
         println!("result: {}", divided / divisor);
        Some(divided / divisor)
    }
}

pub fn try_division(dividend: i32, divisor: i32) {
     match checked_division(dividend, divisor) {
         Some(quotient) =>  println!("{} / {} = {}", dividend, divisor, quotient),
         None => println!("{} / {} failed!", dividend, divisor)
     }   
}

pub fn get_dog_name() -> Option<String> {
     Some("k".to_string())
}

pub fn option_7() {
    let mayby_name = get_dog_name();
 //   let name1 = mayby_name.unwrap();
 //   let name2: String = mayby_name.unwrap_or(String::from("Fido"));
     let name3: String = mayby_name.unwrap_or_else(|| String::from("Fido"));
 //    let name4: String = mayby_name.unwrap_or_default();
    println!("{}", name3)
}
use std::fs::File;

pub fn result_1() {
    let maybe_file: Result<std::fs::File, std::io::Error> = File::open("foo.txt");
  //  let file_error: std::io::Error = maybe_file.unwrap_err();
    let maybe_file_error: Option<std::io::Error> = maybe_file.err();
}

//////////////////////////


struct Dog {
   name: String,
   breed: Breed,     
}

enum Breed {
   Labrador,
   Shepherd 
}

pub fn get_name_ckecked() {
    let mayby_name = get_dog_name();

    let dog1 = mayby_name.map(|dog_name| Dog {
        name: dog_name,
        breed: Breed::Labrador
    });
    print!("{}", dog1.unwrap().name)

    
}

 #[derive(Debug)]
    pub enum MathError {
        DivisionByZero,
        NonPositiveLogarithm,
        NegativeSquareRoot,
}

pub type MathResult = Result<i32, MathError>;

 pub fn div(x: i32, y: i32) -> MathResult {
        if y == 0 {
            // This operation would `fail`, instead let's return the reason of
            // the failure wrapped in `Err`
            Err(MathError::DivisionByZero)
        } else {
            // This operation is valid, return the result wrapped in `Ok`
            Ok(x / y)
        }
 }

  pub fn sqrt(x: i32) -> MathResult {
        if x < 0 {
            Err(MathError::NegativeSquareRoot)
        } else {
            Ok(x)
        }
    }

    pub fn ln(x: i32) -> MathResult {
        if x <= 0 {
            Err(MathError::NonPositiveLogarithm)
        } else {
            Ok(x)
        }
    }

 // `op(x, y)` === `sqrt(ln(x / y))`
pub fn op(x: i32, y: i32) -> i32 {
    // This is a three level match pyramid!
    match div(x, y) {
        Err(why) => panic!("{:?}", why),
        Ok(ratio) => match ln(ratio) {
            Err(why) => panic!("{:?}", why),
            Ok(ln) => match sqrt(ln) {
                Err(why) => panic!("{:?}", why),
                Ok(sqrt) => sqrt,
            },
        },
    }
}





