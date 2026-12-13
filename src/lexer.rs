pub enum Token {
    Name(String),
    Number(i128),
    Equals,
    Plus,
    Minus,
    Multiply,
    Divide,
    Exponent,
}

pub fn lex(txt: &str) -> Vec<Token> {
    let mut tokens: Vec<Token> = Vec::new();
    let mut finger = txt.chars().peekable();

    while let Some(letter) = finger.next() {
        match letter {
            '+' => tokens.push(Token::Plus),
            '-' => tokens.push(Token::Minus),
            '=' => tokens.push(Token::Equals),
            '*' => tokens.push(Token::Multiply),
            '/' => tokens.push(Token::Divide),
            '^' => tokens.push(Token::Exponent),

            d if d.is_ascii_digit() => {
                let mut number = String::new();
                number.push(d);

                while let Some(&next) = finger.peek() {
                    if next.is_ascii_digit() {
                        number.push(next);
                        finger.next();
                    } else {
                        break;
                    }
                }

                let value = number.parse::<i128>().unwrap();
                tokens.push(Token::Number(value));
            }

            c if c.is_ascii_alphabetic() => {
                let mut name = String::new();
                name.push(c);

                while let Some(&next) = finger.peek() {
                    if next.is_ascii_alphabetic() {
                        name.push(next);
                        finger.next();
                    } else {
                        break;
                    }
                }

                tokens.push(Token::Name(name));
            }

            _ => {}
        }
    }
    tokens
}
