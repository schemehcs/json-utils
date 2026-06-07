use json_utils::{dumper, parser::Parser};
use std::io::{Read, stdin};

fn main() {
    let mut buf = String::new();
    stdin()
        .lock()
        .read_to_string(&mut buf)
        .expect("missing input");
    let mut parser = Parser::new(&buf);
    let json = parser.parse().expect("malformed input");
    let dumped = dumper::compact(&json).expect("invalid json ast");
    println!("{dumped}");
}
