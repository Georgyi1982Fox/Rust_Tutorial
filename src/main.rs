use std::ptr::null;

mod lib;
mod utols {
    pub mod core;
}
mod lessons {
    pub mod stringLesson;
    pub mod mapsLessons;
    pub mod functions;
    pub mod slice_samples;
    pub mod smart_pointers;
    pub mod option_results;
    pub mod structs;
    pub mod generics;
    pub mod traits;
}




fn main() {
    // lib::function();
    // utols::core::function();

    // lessons::stringLesson::string_tests::test1();
    // lessons::stringLesson::string_tests::test2();
    // lessons::stringLesson::string_tests::test3();
    // lessons::stringLesson::string_tests::test4();
    // lessons::stringLesson::string_tests::test5();
    // lessons::stringLesson::string_tests::test6();
    // let s = lessons::stringLesson::string_tests::test7("Fuck you");
    // println!("{}", s);

   // lessons::mapsLessons::maps::test02();
    // lessons::mapsLessons::maps::extractIf();
    // lessons::mapsLessons::maps::hasher();

    // let res = lessons::functions::factorial(5);
    // println!("{}", res);

    // let res2 = lessons::functions::fibonachi(7);
    // println!("{}", res2);

    // let res3 = lessons::functions::fibonacci_rec(9);
    // println!("{}", res3);

    // let res4 = lessons::functions::bubble_sort(5, 57, 9, 7);
    // println!("{:?}", res4);

    // let mut list = vec![43, 89, 14, 56, 4, 9];
    // list.push(1);

    // lessons::functions::selection_sort(&mut list);
    // println!("{:?}", list);

    // let mut list = vec![43, 89, 14, 56, 4, 9];
    // list.push(1);

    // lessons::functions::insertion_sort(&mut list);
    // println!("{:?}", list);

    // let mut list = vec![43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::functions::shell_sort(&mut list);
    // println!("{:?}", list);

    // let mut list = vec![43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::functions::merge_sort(&mut list);
    // println!("{:?}", list);

    // let mut list = [43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::functions::quick_sort(&mut list, 1, 9);
    // println!("{:?}", list);

    //############### slices

    // let mut arr = [43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::slice_samples::slice_1(&arr[2..5]);

    // let mut arr = [43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::slice_samples::slice_1(&arr[arr.len() - 1..]);

    // let mut arr = [43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::slice_samples::slice_2(&arr[2..7]);

    // let mut arr = [43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::slice_samples::slice_1(&arr[1..4]);

    // let mut arr = [43, 89, 14, 56, 4, 9, 19, 37, 33, 29];
    // lessons::slice_samples::slice_ref_sample();

    // lessons::slice_samples::slice_ref_sample2();


    //Box

    // lessons::smart_pointers::sample_3();

    //Rc
    //  lessons::smart_pointers::rc_1();

    //Arc
   // lessons::smart_pointers::casher_impl();
   //lessons::option_results::op(8,4);
   //lessons::generics::checked_average();

   //traits
 


//    lessons::traits::assoc_types_test_1();
   lessons::traits::sorting_of_dots();

   


 






    

}
