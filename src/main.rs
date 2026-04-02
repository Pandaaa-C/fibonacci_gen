fn main() {
    let mut n = 0;
    let mut last = 1;

    println!("Fibonacci sequence: {n}+{last}={}", n + last);

    loop {
        let calc = next_fibonacci(n, last);
        n = calc.0;
        last = calc.1;

        let sum = match n.checked_add(last) {
            Some(s) => s,
            None => {
                println!("Reached the u64 limit!");
                break;
            }
        };
        
        println!("Fibonacci sequence: {n}+{last}={}", n + last);
    }
}

fn next_fibonacci(mut n: u64, mut last: u64) -> (u64, u64){
    let sum = n + last;
    n = last;
    last = sum;
    (n, last)
}
