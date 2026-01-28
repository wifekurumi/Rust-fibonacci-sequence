use std::collections::VecDeque;
use std::io;

fn main() {
    println!("請輸入數列長度");
    let mut num = String::new();
    io::stdin().read_line(&mut num).expect("讀行失敗");

    let num = num.trim().parse::<usize>().expect("這不是數字！");

    let mut a = VecDeque::from([0, 1]);

    println!("a[{}] = {}", 1, a[0]);
    if num == 1 {
        return;
    }
    println!("a[{}] = {}", 2, a[1]);
    if num == 2 {
        return;
    }

    for index in 3..=num {
        let first = VecDeque::pop_front(&mut a).expect("找不到元素！");
        let last = first + a[0];
        println!("a[{index}] = {last}");
        VecDeque::push_back(&mut a, last);
    }
}

//fn generator(times: usize, storage: &mut Vec<usize>) -> usize {
//    let result = if times == 1 {
//        0
//    } else if times == 2 {
//        1
//    } else {
//        generator(times - 2, storage) + generator(times - 1, storage)
//    };
//    storage[times - 1] = result;
//    result
//}
//for i in (1..=num) {
//    if (i < 2) {
//        println!("[{}] : 1", i)
//    } else {
//        println!("[{}] : 1", i)
//    };
//}
