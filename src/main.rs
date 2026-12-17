use interpreter::{interpreter::Interpreter, parser::Parser, scanner::Scanner};
use std::{
    env, fs,
    io::{self, Result},
};

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    /*
    env should be at runtime without dropping, constructed before run (especially
    before run_prompt(REPL)) cuz env needs to live as long as the program
    */
    match args.len() {
        1 => run_prompt()?,
        2 if args[1] == "--help" => println!("Usage: cargo run -- <file>.lox"),
        2 => {
            let source = fs::read_to_string(args[1].clone())?;
            run(source);
        }
        _ => (),
    }

    Ok(())
}

fn run_prompt() -> Result<()> {
    loop {
        let mut line = String::new();
        let _ = io::stdin().read_line(&mut line)?;
        run(line)
    }
}

fn run(source: String) {
    let source_as_chars = &source.chars().collect::<Vec<char>>();
    let mut scanner = Scanner::new(&source_as_chars);
    let Ok(tokens) = scanner.tokenize().inspect_err(|err| err.report()) else {
        return;
    };

    let token_types_dbg: Vec<&str> =
        tokens.iter().map(|token| token.get_token_type().as_str()).collect();
    println!("tokens -> {token_types_dbg:?}");

    let mut parser = Parser::new(tokens);
    let Ok(stmts) = parser.parse().inspect_err(|err| err.report()) else {
        return;
    };

    println!("parser -> {:#?}", stmts);

    let mut interpreter = Interpreter::default();
    interpreter.interpret(stmts);
}
