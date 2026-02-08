mod tokenizer;
mod parser;
use crate::tokenizer::json_tokenizer::Tokenizer;
use crate::parser::json_parser::Parser;

fn main() {
    let test_json = String::from("{ \"this_is_a_key\": \"this_is_a_value\" , \"a\": [], \"c\": 3}");
    let test_json = String::from("[\"Au0000B\"]");
        

    let mut tokenizer = Tokenizer::new(test_json);
    let tokens = tokenizer.scan_tokens();
     
    println!("Hi this was executed!");
    for token in tokens {
        println!("{:?}", token);
    }

    let mut parser = Parser::new(tokens);
    let value = parser.parse();
    println!("{:?}", value.unwrap());
}
