pub fn factorial(n: u64) -> u64 {
    if n == 0 { 1 }                 // базовый случай: 0! = 1
    else { n * factorial(n - 1) }   // рекурсивный шаг
    
}

pub fn tail_factorial(n: u64, acc: u64) -> u64 {
        if n == 0 { acc }
     else  { tail_factorial(n - 1, acc * n) }
}

pub fn factorial2(n: u64) -> u64 {
    tail_factorial(n, 1)            // «обёртка» для пользователя
}

struct Node {
  value: i32,
  left:  Option<Box<Node>>,
  right: Option<Box<Node>>,     
}

pub fn sum(node: &Option<Box<Node>>) -> i32 {
    match node {
        None => 0,                                         // пустая ветка
        Some(n) => n.value + sum(&n.left) + sum(&n.right), // рекурсивный обход
    }
}

pub fn fibonachi(n: u64) -> u64 {
     //F(n) = F(n-1) + F(n-2), где n > 1.
     if n == 0 {
        return 0;
    }
    if n == 1 {
        return 1;
    }

    let mut a: u64 = 0; // F(0)
    let mut b: u64 = 1; // F(1)

    for _ in 2..=n {
        let temp = a + b; // Вычисляем F(i)
        a = b;          // Обновляем a на F(i-1)
        b = temp;       // Обновляем b на F(i)
    }
    b // Возвращаем F(n)
}

pub fn fibonacci_rec(n: u64) -> u64 {
     match n {
        0 => 0, // Базовый случай: первое число Фибоначчи — 0
        1 => 1, // Базовый случай: второе число Фибоначчи — 1
        _ => fibonacci_rec(n - 1) + fibonacci_rec(n - 2), // Рекурсивный вызов1

        
    }    
}

pub fn bubble_sort(a: u32, b: u32, c: u32, d: u32) -> Vec<u32> {
        let mut list = vec![a, b, c, d];
        let len = list.len();
        let mut swapped;

      for i in 0..len {
        swapped = false;

        for j in 0..(len - 1 - i) {
              if list[j] > list[j + 1] {
                list.swap(j, j + 1);
                swapped = true;
              }
        }
        if !swapped {
            break;
        }
      }
      
       return list;
}


pub fn selection_sort(arr: &mut Vec<u32>) {

    let len = arr.len();
    for i in 0..len {
        let mut min_idx = i;
        for j in (i + 1)..len {
            if arr[j] < arr[min_idx] {
                min_idx = j;
            }
        }
        // Swap the found minimum element with the current element
        arr.swap(i, min_idx);
    }
}

// [6, 17, 87, 6, 12, 7]
pub fn insertion_sort(arr: &mut Vec<u32>) {
    let len = arr.len();

    for i in 1..len {
        let mut j = i;

        while j > 0 && arr[j] < arr[j - 1] {

            let mut temp = arr[j - 1];
            arr[j - 1] = arr[j];
            arr[j] = temp;

            // arr.swap(j - 1, j);

            j -= 1;
        }
    }
}

pub fn shell_sort(arr: &mut Vec<u32>) {
    let n = arr.len();

    
    let mut gap = n / 2; //8

    
    while gap > 0 {

        for i in gap..n {

            let temp = arr[i];
            let mut j = i;

            // Shift elements that are greater than temp
            while j >= gap && arr[j - gap] > temp {
                arr[j] = arr[j - gap];
                j -= gap;
            }
            arr[j] = temp;
        }
       
        gap /= 2; // Reduce the gap
    }
}



// merge sort
pub fn merge_sort(arr: &mut [u32]) {
    let len = arr.len();
    if len <= 1 {
        return; // Base case: already sorted
    }

    let mid = len / 2;
    let (left, right) = arr.split_at_mut(mid);
   // let left  = 

    merge_sort(left);
    merge_sort(right);

    // Merge the sorted halves
    let mut temp = Vec::with_capacity(len);
    let mut i = 0;
    let mut j = 0;

    // Create copies of the sorted halves for merging
    let left_copy = left.to_vec();
    let right_copy = right.to_vec();

    while i < left_copy.len() && j < right_copy.len() {
        if left_copy[i] <= right_copy[j] {
            temp.push(left_copy[i]);
            i += 1;
        } else {
            temp.push(right_copy[j]);
            j += 1;
        }
    }

    // Append remaining elements
    while i < left_copy.len() {
        temp.push(left_copy[i]);
        i += 1;
    }
    while j < right_copy.len() {
        temp.push(right_copy[j]);
        j += 1;
    }

    // Copy sorted elements back to the original array
    for (idx, &val) in temp.iter().enumerate() {
        arr[idx] = val;
    }

}






// quick sort
pub fn quick_sort(arr: &mut [u32], begin: usize, end: usize) {
    if arr.len() < 2 {
       return;
    }
    let pivot_index = partition(arr);
    quick_sort(arr, begin, pivot_index - 1);
    quick_sort(arr, pivot_index + 1, end);

}

fn partition(arr: &mut [u32]) -> usize {

    let len = arr.len();

    let pivot = len - 1;
    let mut i = 0;

    for j in 0..len {
        if arr[j] <= arr[pivot] {
            arr.swap(i, j);
        }
    }

    arr.swap(i, pivot);

    return i;
}



// counting sort 




