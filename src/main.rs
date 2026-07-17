use std::env;
use std::fs;
use std::io::{self, Write};
use std::process;

// Assume these exist somewhere else in your project
// use crate::scanner::Scanner;
// use crate::token::Token;
mod token_type;
mod token;
mod scanner;

mod ast;
mod ast_printer;

mod parser;
mod interpreter;

mod tools;

mod environment;

mod lox_callable;
mod lox_function;

mod resolver;

mod lox_class;
mod lox_instance;

use crate::ast_printer::AstPrinter;
use crate::interpreter::{RuntimeError, Interpreter};
use crate::resolver::Resolver;
use crate::token::Token;
use crate::scanner::Scanner;
use crate::parser::{Parser};
use crate::tools::generate_ast::generate_ast;

const GENERATE_AST_MODE: bool = false;
const PRINT_AST: bool = true;

fn main() {
    if GENERATE_AST_MODE{
        generate_ast("src/ast").expect("Failed to generate AST");
        process::exit(0);
    }

    let args: Vec<String> = env::args().collect();

    let result = if args.len() > 2 {
        println!("Usage: rlox [script]");
        process::exit(64);
    } else if args.len() == 2 {
        Lox::run_file(&args[1])
    } else {
        Lox::run_prompt()
    };

    if result.is_err() {
        process::exit(65);
    }
}

struct Lox;
impl Lox{
fn run_file(path: &str) -> Result<(), ()> {
    let mut interpreter = Interpreter::new();

    let source = fs::read_to_string(path)
        .unwrap_or_else(|err| {
            eprintln!("Error reading file: {}", err);
            process::exit(74);
        });

    Lox::run(&source, &mut interpreter)
}

fn run_prompt() -> Result<(), ()> {
    let stdin = io::stdin();
    let mut line = String::new();

    let mut interpreter = Interpreter::new();

    loop {
        print!("> ");
        io::stdout().flush().unwrap();

        line.clear();

        if stdin.read_line(&mut line).unwrap() == 0 {
            break;
        }

        let _ = Lox::run(&line, &mut interpreter);
    }

    Ok(())
}

fn run(source: &str, interpreter: &mut Interpreter) -> Result<(), ()> {
    let scanner: Scanner = Scanner::new(source);
    let tokens: Vec<Token>  = scanner.scan_tokens();

    let mut parser: Parser = Parser::new(tokens);
    //stop if there was a syntax error
    let Some(statements) = parser.parse() else{
        return Err(());
    };

    if PRINT_AST{
        let mut printer = AstPrinter::new();
        println!("{}", printer.print_statements(&statements));
    }

    let mut resolver: Resolver = Resolver::new(interpreter);
    match resolver.resolve_list(&statements){
        Err(_) => return Err(()),
        _ => ()
    }


    //println!("{}", AstPrinter{}.print(expression.clone()));
    match interpreter.interpret(statements){
        Ok(_) => (),
        Err(e) => {
            Lox::runtime_error(e);
            return Err(());
        }
    }

    Ok(())
}

fn error(line: usize, message: String) -> Result<(), ()> {
    Lox::report(line, String::from(""), message);
    Err(())
}

fn runtime_error(error: RuntimeError){
    match error{
        RuntimeError::Error { token, message } => eprintln!("[line {}, at '{}'] Error: {}", token.line, token.lexeme, message),
        RuntimeError::Return(_) => eprintln!("Cannot return from global scope.")
    }
}

fn report(line: usize, location_where: String, message: String) {
    eprintln!("[line {line}] Error {location_where}: {message}");
}

}