# 🔢 Fibonacci Generator

A simple command-line Fibonacci sequence generator written in Rust. Generates the sequence up to the limits of a `u64`, with safe overflow handling.

## Features

- Generates the full Fibonacci sequence up to `u64::MAX` (~18.4 quintillion)
- Gracefully stops at overflow instead of panicking
- Prints each step in `a+b=sum` format

## Getting Started

### Prerequisites

- [Rust](https://www.rust-lang.org/tools/install) (1.56+)

### Installation

```bash
git clone https://github.com/Pandaaa-C/fibonacci_gen.git
cd fibonacci_gen
```

### Run

```bash
cargo run
```

## Example Output

```
Fibonacci sequence: 0+1=1
Fibonacci sequence: 1+1=2
Fibonacci sequence: 1+2=3
Fibonacci sequence: 2+3=5
Fibonacci sequence: 3+5=8
Fibonacci sequence: 5+8=13
...
Fibonacci sequence: 4660046610375530309+7540113804746346429=12200160415121876738
Reached u64 limit!
```

The sequence terminates at the **93rd number**, where the next value would exceed `u64::MAX` (18,446,744,073,709,551,615).

## How It Works

Each iteration calls `next_fibonacci` which advances the sequence by one step:

```
n    = last
last = n + last
```

Overflow is handled with Rust's `checked_add`, which returns `None` instead of panicking when the result would exceed `u64::MAX`.

## Project Structure

```
src/
└── main.rs   # Main loop and next_fibonacci function
```

## License

This project is open source and available under the [MIT License](LICENSE).