mod lexer;
use lexer::lex;

//example test
fn main() {
    let tokens = lex("x = 53 + 3");
    println!("{}", tokens.len());
}
