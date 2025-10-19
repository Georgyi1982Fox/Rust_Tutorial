pub fn slice_1(slice: &[i32]) {  

    for &item in slice {
       println!("{}", item);
    }  
}

pub fn slice_2(slice: &[i32]) {  
     for &item in slice {
        let res = item * 2;
        println!("{}", res);
     }    
}

pub fn slice_3(slice: &[u32]) {
      
}

pub fn slice_ref_sample() {
    let mut s = String::from("Hello");
    //let r1 = &s; // неизменяемая ссылка
    let r2 = &mut s; // ошибка: r1 и r2 одновременно
    //println!("{}", r1);
    r2.push_str(", world!");
    println!("{}", r2);
    println!("{}", s);
}

struct User<'a> {
    name: &'a str,
}

pub fn slice_ref_sample2() {
    let username = String::from("George");
    let user = User{name: &username};
    println!("Имя пользователя: {}", user.name);

}






