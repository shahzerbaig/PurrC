use crate::file;
use crate::lexer;
use crate::repl;
use crate::token::TokenKind;
use std::env;
use std::io;
use std::io::Write;

pub fn check_input() {
    let args: Vec<String> = env::args().collect();

    // check is the arguments (File) is passed.
    if args.len() <= 1 {
        loop {
            // Go into repl
            print!(">> ");
            io::stdout().flush().unwrap();
            let repl_env = repl::repl();

            let take_input = &repl_env.get_input;
            let choice = take_input;

            println!("{:#?}, is from args", take_input);

            if choice == "exit" {
                break;
            }
        }
    } else {
        // reads the file and invoke the lexer
        let filename = match file::read_file_name() {
            Ok(name) => name,
            Err(e) => {
                eprintln!("{e}");
                std::process::exit(1); // or exit(0) if you truly want "success"
            }
        };

        println!("{}", filename);
        let input: String = match std::fs::read_to_string(&filename) {
            Ok(content) => content,
            Err(e) => panic!("failed to read {filename:?}: {e}"),
        };

        let mut lexer = lexer::Lexer::new(&input);

        loop {
            let token = lexer.next_token();

            println!("{:?}", token);

            if token.kind == TokenKind::EOF {
                break;
            }
        }
    }
}
