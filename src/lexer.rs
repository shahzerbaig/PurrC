// read_char()
// next_token()
// skip_whitespace()

// Lexer is used to do lexical analysis and convert the SOURCE CODE into TOKEN.
use crate::token::{self, Token, TokenKind};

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

    fn skip_whitespace(&mut self) {
        while let Some(ch) = self.current_char() {
            if ch.is_whitespace() {
                self.position += 1;
            } else {
                break;
            }
        }
    }
    fn read_identifier(&mut self) -> String {
        let start = self.position;

        while let Some(ch) = self.current_char() {
            if ch.is_alphanumeric() || ch == '_' {
                self.position += 1;
            } else {
                break;
            }
        }

        self.input[start..self.position].iter().collect()
    }

    fn read_number(&mut self) -> String {
        let start = self.position;

        while let Some(ch) = self.current_char() {
            if ch.is_ascii_digit() {
                self.position += 1;
            } else {
                break;
            }
        }
        self.input[start..self.position].iter().collect()
    }

    pub fn next_token(&mut self) -> Token {
        self.skip_whitespace();

        let position = self.position;

        let ch = match self.current_char() {
            Some(ch) => ch,
            None => {
                return Token {
                    kind: TokenKind::EOF,
                    literal: String::new(),
                    position,
                };
            }
        };

        let (kind, literal) = match ch {
            '+' => (TokenKind::Plus, ch.to_string()),
            '-' => (TokenKind::Minus, ch.to_string()),
            // '*' => (TokenKind::Asterisk, ch.to_string()),
            '/' => (TokenKind::Slash, ch.to_string()),
            // '(' => (TokenKind::LParen, ch.to_string()),
            // ')' => (TokenKind::RParen, ch.to_string()),
            '=' => {
                if self.peek_char() == Some(&'=') {
                    self.position += 1;
                    (TokenKind::Equal, "==".to_string())
                } else {
                    (TokenKind::Assign, "=".to_string())
                }
            }
            '!' => {
                if self.peek_char() == Some(&'=') {
                    self.position += 1;
                    (TokenKind::NotEqual, "!=".to_string())
                } else {
                    (TokenKind::Bang, '!'.to_string())
                }
            }

            ch if ch.is_ascii_digit() => {
                let literal = self.read_number();
                return Token {
                    kind: TokenKind::Integer,
                    literal,
                    position,
                };
            }

            ch if ch.is_ascii_alphabetic() || ch == '_' => {
                let literal = self.read_identifier();
                return Token {
                    kind: TokenKind::Identifier,
                    literal,
                    position,
                };
            }
            _ => (TokenKind::Illegal, ch.to_string()),
        };
        self.position += 1;
        Token {
            kind,
            literal,
            position,
        }
    }
}
