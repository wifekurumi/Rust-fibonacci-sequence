use std::collections::HashMap;
use std::io;
fn main() {
    println!("請輸入數列長度");
    let mut num = String::new();
    io::stdin().read_line(&mut num).expect("讀行失敗");

    let num = num.trim().parse::<usize>().expect("這不是數字！");

    let mut a = HashMap::<usize, usize>::new();
    generator(num, &mut a);

    for index in 1..=num {
        println!("a[{index}] = {}", a.get(&index).expect("未找到！"));
    }
}

fn generator(times: usize, storage: &mut HashMap<usize, usize>) -> usize {
    let result = if times == 1 {
        0
    } else if times == 2 {
        1
    } else {
        generator(times - 1, storage) + generator(times - 2, storage)
    };
    storage.insert(times, result);
    result
}

//for i in (1..=num) {
//    if (i < 2) {
//        println!("[{}] : 1", i)
//    } else {
//        println!("[{}] : 1", i)
//    };
//}
