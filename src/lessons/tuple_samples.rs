pub fn tuple_1() {
   let point: (i32, bool, &str) = (3, false, "gio");
   let tup = (2, true, "Go");
   let single = (5, );
   let empty = ();
   point.t.0;
   println!("{}", t.0);
   //t.0, t.1	Только compile‑time индексы от 0 до N‑1.
   let (x, y, z) = point;  //Деструктуризация , Можно сразу объявлять mut, делать _‑плейсхолдеры.
   println!("{}", point.t.2);

   let (head, .., tail) = (1,2,3,4); //Распаковывает начало/конец, остальное игнорируется 
   
   /*
   match person {
    (name, age, true) if age >= 18 => println!("{name} совершеннолетний(ая)"),
    (_,   _,  _)                  => println!("Кто-то несовершеннолетний или неактивен"),
}
    */

}

pub fn div_rem(a: i32, b: i32) -> (i32, i32) {
    (a / b, a % b)        // ← возвращаем частное и остаток
    //let (q, r) = div_rem(17, 5);
}

//Если нужен кортеж длиннее 12, придётся писать обёртку‑структуру 
//или свои трейтовые имплементации с помощью proc‑маркеров.
//Tuple structs и Newtype pattern
struct Millimeters(u32);  // tuple struct
struct Meters(u32);

fn add_distance(a: Millimeters, b: Meters) -> Millimeters {
    Millimeters(a.0 + b.0 * 1000)
}


pub fn tuple_2() {
    let tup = (String::from("abc"), vec![1, 2, 3]);

    let (s, v) = tup;   // move обеих переменных
    // println!("{:?}", tup.0);  // ошибка: tup перемещён

    let ref_tup = (&tup.0, &tup.1);          // заимствуем &T
    let refmut_tup = (&mut s.clone(), &mut v.clone());     
}
