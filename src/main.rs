enum Token {
    Name(String),
    Number(i128),
    Equals,
    Plus,
    Minus,
    Multiply,
    Divide,
    Exponent,
}

fn lex(txt: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    for item in txt.chars() {
        match item {
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '=' => tokens.push(Token::Equals),
            '*' => tokens.push(Token::Multiply),
            '/' => tokens.push(Token::Divide),
            '^' => tokens.push(Token::Exponent),
            _ => {}
        }
    }
    tokens
}

fn main() {
    let tokens = lex("x = 5 + 3");
    println!("{}", tokens.len());
}
