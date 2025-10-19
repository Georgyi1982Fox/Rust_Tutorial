pub mod maps {
   use std::collections::HashMap;
   use std::hash::RandomState;

   pub fn map_test01(){
      let mut scores = HashMap::new();
      scores.insert("Alice", 42);
      scores.insert("Bob", 50);  
   }

   
#[derive(Hash, Eq, PartialEq, Debug)]
struct Viking {
    name: String,
    country: String,
}

impl Viking {
    /// Creates a new Viking.
    fn new(name: &str, country: &str) -> Viking {
        Viking { name: name.to_string(), country: country.to_string() }
    }


}

pub fn test02() {
   let vikings = HashMap::from([
    (Viking::new("Einar", "Norway"), 25),
    (Viking::new("Olaf", "Denmark"), 24),
    (Viking::new("Harald", "Iceland"), 12),
   ]);

   for (viking, health) in &vikings {
      println!("{viking:?} has {health:?} hp");
   }
}

pub fn extractIf() {
   use std::collections::HashMap;
   let mut map: HashMap<i32, i32> = (0..8).map(|x| (x, x)).collect();
   let extracted: HashMap<i32, i32> = map.extract_if(|k, _v| k % 2 == 0).collect();

   let mut evens = extracted.keys().copied().collect::<Vec<_>>();
   let mut odds = map.keys().copied().collect::<Vec<_>>();
   evens.sort();
   odds.sort();

   

   assert_eq!(evens, vec![0, 2, 4, 6]);
   assert_eq!(odds, vec![1, 3, 5, 7]);
}

pub fn hasher() {

  let hasher = RandomState::new();
  let map: HashMap<i32, i32> = HashMap::with_hasher(hasher);
  let hasher: &RandomState = map.hasher();
  

}


}

// keys()

// let mut vec: Vec<&str> = map.into_keys().collect();
// // The `IntoKeys` iterator produces keys in arbitrary order, so the
// // keys must be sorted to test them against a sorted array.
// vec.sort_unstable();
// assert_eq!(vec, ["a", "b", "c"]);

// values()

// values_mut()

// let mut vec: Vec<i32> = map.into_values().collect();

// for (key, val) in map.iter() {
//     println!("key: {key} val: {val}");
// }


