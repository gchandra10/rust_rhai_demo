use rhai::{Engine, Scope};
use std::{env, fs};

fn main() {
    let engine = Engine::new();

    let file = env::args().nth(1).unwrap_or("rule1.rhai".to_string());
    let script = fs::read_to_string(file).unwrap();

    let mut scope = Scope::new();
    scope.push("amount", 1000.0);

    let result: f64 = engine.eval_with_scope(&mut scope, &script).unwrap();

    println!("Final Amount: {}", result);
}