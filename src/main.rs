use std::io;

fn main() {
    println!("請輸入數列長度");
    let mut num = String::new();
    io::stdin().read_line(&mut num).expect("讀行失敗");

    let num = num.trim().parse::<usize>().expect("這不是數字！");

    let mut a = Vec::<usize>::new();
    a.resize(num, 0);
    generator(num, &mut a);

    a.sort();
    let mut i = 1;
    for element in &a {
        println!("a[{i}] = {element}");
        i += 1;
    }
}

fn generator(times: usize, storage: &mut Vec<usize>) -> usize {
    let result = if times == 1 {
        0
    } else if times == 2 {
        1
    } else {
        generator(times - 2, storage) + generator(times - 1, storage)
    };
    storage[times - 1] = result;
    result
}
//for i in (1..=num) {
//    if (i < 2) {
//        println!("[{}] : 1", i)
//    } else {
//        println!("[{}] : 1", i)
//    };
//}
