use interpreter::{interpreter::Interpreter, parser::Parser, scanner::Scanner};
use std::{
    env, fs,
    io::{self, Result},
};

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();

    match args.len() {
        1 => run_prompt()?,
        2 if args[1] == "--help" || args[1] == "-h" => print_help(),
        2 => {
            let source = fs::read_to_string(&args[1])?;
            run(&source);
        }
        3 if args[2] == "--tokens" => {
            let source = fs::read_to_string(&args[1])?;
            print_tokens(&source)
        }
        3 if args[2] == "--tokens-type" => {
            let source = fs::read_to_string(&args[1])?;
            print_tokens_type(&source)
        }
        3 if args[2] == "--ast" => {
            let source = fs::read_to_string(&args[1])?;
            print_ast(&source)
        }
        _ => {
            eprintln!("Invalid argument");
            print_help();
        }
    }

    Ok(())
}

fn print_help() {
    eprintln!(
        "Usage:
        cargo run <file.lox>               |-> run the interpreter from this given file
        cargo run                             |-> run the REPL
        cargo run <file.lox> --tokens      |-> output tokens from given file
        cargo run <file.lox> --tokens-type |-> output tokens type from given file
        cargo run <file.lox> --ast output  |-> the ast from given file

        cargo run -- --help                   |-> show help
        cargo run -- -h                       |-> show help
        "
    );
}

fn print_tokens_type(source: &str) {
    let source_as_chars = source.chars().collect::<Vec<char>>();

    let mut scanner = Scanner::new(&source_as_chars);
    let Ok(tokens) = scanner.tokenize().inspect_err(|err| err.report()) else {
        return;
    };

    let token_types_dbg: Vec<&str> =
        tokens.iter().map(|token| token.get_token_type().as_str()).collect();

    println!("{token_types_dbg:?}");
}

fn print_tokens(source: &str) {
    let source_as_chars = source.chars().collect::<Vec<char>>();

    let mut scanner = Scanner::new(&source_as_chars);
    let Ok(tokens) = scanner.tokenize().inspect_err(|err| err.report()) else {
        return;
    };

    println!("{tokens:#?}");
}

fn print_ast(source: &str) {
    let source_as_chars = source.chars().collect::<Vec<char>>();

    let mut scanner = Scanner::new(&source_as_chars);
    let Ok(tokens) = scanner.tokenize().inspect_err(|err| err.report()) else {
        return;
    };

    let mut parser = Parser::new(tokens);
    let Ok(stmts) = parser.parse().inspect_err(|err| err.report()) else {
        return;
    };

    println!("parser -> {:#?}", stmts);
}

fn run_prompt() -> Result<()> {
    loop {
        let mut line = String::new();
        let _ = io::stdin().read_line(&mut line)?;
        run(&line)
    }
}

fn run(source: &str) {
    let source_as_chars = source.chars().collect::<Vec<char>>();

    let mut scanner = Scanner::new(&source_as_chars);
    let Ok(tokens) = scanner.tokenize().inspect_err(|err| err.report()) else {
        return;
    };

    let mut parser = Parser::new(tokens);
    let Ok(stmts) = parser.parse().inspect_err(|err| err.report()) else {
        return;
    };

    let mut interpreter = Interpreter::default();
    let _ = interpreter.interpret(stmts).inspect_err(|err| err.report());
}
