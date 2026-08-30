use std::error::Error;
use std::fmt::Debug;
use std::fs::File;
use std::io::Read;
use std::str::FromStr;
use std::{env, fmt};

use crate::TokenType::INTLITERAL;

#[derive(Debug)]
struct CompileError {
    message: String,
}

impl fmt::Display for CompileError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        return write!(f, "Error: {}", self.message);
    }
}

impl Error for CompileError {}

enum TokenType {
    EMPTY,
    NEWLINE,
    RETURN,
    IF,
    OPENBLOCK,
    CLOSEBLOCK,
    UNEXPECTED,
    EQUAL,
    INTLITERAL,
    FLOATLITERAL,
    SEMICOLON,
}

struct Token {
    t_type: TokenType,
    value: Option<String>,
}

fn token_to_string(target: Token) -> String {
    let t: &str;
    match target.t_type {
        TokenType::RETURN => t = "return",
        TokenType::EQUAL => t = "equal",
        TokenType::INTLITERAL => t = "int literal",
        TokenType::FLOATLITERAL => t = "float literal",
        TokenType::OPENBLOCK => t = "open block",
        TokenType::CLOSEBLOCK => t = "close block",
        TokenType::UNEXPECTED => t = "unexpected",
        TokenType::IF => t = "if",
        TokenType::SEMICOLON => t = "semicolon",
        TokenType::NEWLINE => t = "newline",
        _ => t = "Friskobar forgot to implement turning this token to a string.",
    }

    let mut f: String = String::from_str(t).unwrap();
    if target.value.is_some() {
        f.push_str(": ");
        f.push_str(target.value.unwrap().as_str());
    }

    return f;
}

fn tokenize_word(buf: &String) -> Token {
    if buf.is_empty() {
        return Token {
            t_type: TokenType::UNEXPECTED,
            value: Some("Empty token.".to_string()),
        };
    }
    //Expect number literal.
    if buf.chars().next().unwrap().is_numeric() {
        let mut all_numeric: bool = true; //Used to guarantee all characters in buf are numeric.
        let mut is_float: bool = false;
        for c in buf.chars() {
            if !c.is_numeric() {
                if c == '.' {
                    is_float = true;
                } else {
                    all_numeric = false;
                    break;
                }
            }
        }
        if !all_numeric {
            return Token {
                t_type: TokenType::UNEXPECTED,
                value: Some(
                    "Unexpected alfabetic character in midst of number literal".to_string(),
                ),
            };
        }
        if is_float {
            return Token {
                t_type: TokenType::FLOATLITERAL,
                value: Some(buf.clone()),
            };
        }
        return Token {
            t_type: TokenType::INTLITERAL,
            value: Some(buf.clone()),
        };
    }
    match buf.as_str() {
        "return" => {
            return Token {
                t_type: TokenType::RETURN,
                value: None,
            };
        }
        "if" => {
            return Token {
                t_type: TokenType::IF,
                value: None,
            };
        }
        "=" => {
            return Token {
                t_type: TokenType::EQUAL,
                value: None,
            };
        }
        _ => {
            return Token {
                t_type: TokenType::EMPTY,
                value: None,
            };
        }
    }
}

fn main() -> Result<(), CompileError> {
    println!("Hello, world!");
    println!("This is the Holy G programming compiler.");
    println!("I have no idea on how to program using rust lmao");
    let mut args: Vec<String> = env::args().collect();
    args.remove(0);

    let result: Option<usize> = args.iter().position(|r| r == "-i");
    if result.is_none() {
        let error: CompileError = CompileError {
            message: String::from_str("Didn't specify file!").unwrap(),
        };
        return Err(error);
    }

    let path: String = args[result.unwrap() + 1].clone();

    let mut file = File::open(path).expect("Couldn't open file!");
    let mut buf: String = String::new();
    file.read_to_string(&mut buf).expect("Couldn't read file!");

    //Tokenify

    let mut token_stack: Vec<Token> = Vec::new();

    let mut wbuf: String = String::with_capacity(256);
    for c in buf.chars() {
        match c {
            ' ' => {
                token_stack.push(tokenize_word(&wbuf));
                wbuf.clear();
                continue;
            }
            ';' => {
                token_stack.push(tokenize_word(&wbuf));
                wbuf.clear();
                let t: Token = Token {
                    t_type: TokenType::SEMICOLON,
                    value: None,
                };
                token_stack.push(t);
            }
            '\n' => {
                tokenize_word(&wbuf);
                wbuf.clear();
                let t: Token = Token {
                    t_type: TokenType::NEWLINE,
                    value: None,
                };
                token_stack.push(t);
            }
            _ => {}
        }
        wbuf.push(c);
    }

    for t in token_stack {
        let string: String = token_to_string(t);
        println!("{}", string);
    }

    return Ok(());
}
