// read_char()
// next_token()
// skip_whitespace()

// Lexer is used to do lexical analysis and convert the SOURCE CODE into TOKEN.
use crate::token;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Lexer {
    input: Vec<char>,
    position: usize,
}

impl Lexer {
    pub fn new(input: &str) -> Self {
        Self {
            input: input.chars().collect(),
            position: 0,
        }
    }

    //Return the current character, or None at the end.

    pub fn current_char(&self) -> Option<char> {
        // let ch = self.input.get(self.position).copied();

        // match ch {
        //     Some(ch) => println!("{}", ch),
        //     None => println!("out of bounds"),
        // }

        self.input.get(self.position).copied()
    }

    pub fn next_char(&mut self) -> Option<char> {
        self.position += 1;
        self.current_char()
    }

    pub fn peek_char(&self) -> Option<&char> {
        self.input.get(self.position + 1)
    }
}
