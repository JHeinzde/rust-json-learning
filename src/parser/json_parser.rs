use crate::tokenizer::json_tokenizer::{TokenType, Value};

use super::super::tokenizer::json_tokenizer::Token;

use std::{collections::HashMap,  rc::Rc};

#[derive(Debug)]
pub struct Parser {
    tokens: Vec<Rc<Token>>,
    current_pos: usize,

}

#[derive(Debug)]
pub struct ParseError {
    message: String
}

#[derive(Debug)]
pub enum JsonValue {
    Object {
        content: HashMap<String, Box<JsonValue>>
    },
    Array {
        content: Vec<JsonValue>
    },
    String{
        s: String
    },
    Number {
        n: f64
    },
    Boolean {
        b: bool
    },
    Null
}

type TokenLink = Rc<Token>;

impl Parser {
    pub fn new(tokens: &Vec<Token>) -> Self {
        let our_tokens: Vec<Rc<Token>> = tokens.iter().map(|t| Rc::new(t.clone())).collect();
        Parser { tokens: our_tokens, current_pos: 0 }
    }
    
    
    pub fn parse(&mut self) -> Result<JsonValue, ParseError> {
        // At the top level only objects and arrays are allowed nothing else.
        self.json_value()
    }

    fn previous(&mut self) -> TokenLink {
        self.tokens.get(self.current_pos - 1).unwrap().clone()
    } 

    fn match_tokens(&mut self, tokens: Vec<TokenType>) -> bool {
        for ty in tokens {
            if self.check(ty) {
                self.advance();
                return true;
            }
        }

        false
    }

    fn check(&mut self, token: TokenType) -> bool {
        if self.is_at_end() {
            return false;
        }

        let current_token = &self.peek().ty;
        token == *current_token
    }

    fn peek(&mut self) -> &Token {
        self.tokens.get(self.current_pos).unwrap()
    }


    fn is_at_end(&mut self) -> bool {
        self.tokens.get(self.current_pos).is_some_and(|t| t.ty == TokenType::Eof)
    }

    fn advance(&mut self) -> TokenLink {
        self.current_pos += 1;
        self.previous()
    }
   
    //TODO: Better error handling with message
    fn consume(&mut self, ty: TokenType, message: String) -> Result<TokenLink, ParseError> {
        if self.check(ty) {
            return Ok(self.advance());
        }

        Err(ParseError {message})
    }

    fn json_value(&mut self) -> Result<JsonValue, ParseError> {
            if self.match_tokens(vec![TokenType::CurlyBraceOpen]) {
                return self.json_object();
            } else if self.match_tokens(vec![TokenType::SquareBracketOpen]) {
                return self.json_array();
            } else if self.match_tokens(vec![TokenType::String]) {
                if let Some(Value::String(s)) = &self.previous().clone().literal {
                   return Ok(JsonValue::String { s: s.clone()});
                }
            } else if self.match_tokens(vec![TokenType::Number]) {
                if let Some(Value::Number(n)) = self.previous().clone().literal {
                    return Ok(JsonValue::Number { n });
                }
            } else if self.match_tokens(vec![TokenType::Null]) {
                return Ok(JsonValue::Null)
            } else if self.match_tokens(vec![TokenType::True, TokenType::False]) && let Some(Value::Boolean(b)) = self.previous().clone().literal {
                    return Ok(JsonValue::Boolean { b })
            }

            Err(ParseError{ message: String::from("Error in json_value") })
    } 

    fn json_object(&mut self) -> Result<JsonValue, ParseError> {

        let mut result: HashMap<String, Box<JsonValue>> = HashMap::new();

        while !self.match_tokens(vec![TokenType::CurlyBraceClose]) {
            let identifier = self.consume(TokenType::String, String::from("expect identifier in value"))?;
            self.consume(TokenType::Colon, String::from("Expect colon between identifier"))?;
            let val = self.json_value()?;
            result.insert(identifier.lexeme.clone().replace("\"", ""), Box::new(val));
            self.consume(TokenType::Comma, String::from("Expect , as a sparator between key: value pairs"))?;
        }
        
        if self.is_at_end() && self.previous().ty != TokenType::CurlyBraceClose {
            Err(ParseError{ message: String::from("Error in Json Object")})
        } else {
            Ok(JsonValue::Object { content: result })
        }
    }


    fn json_array(&mut self) -> Result<JsonValue, ParseError> {
        let mut result = Vec::new();
        while !self.match_tokens(vec![TokenType::SquareBracketClose]) {
            result.push(self.json_value()?);
            self.consume(TokenType::Comma, String::from("Expected , to separate values in json array"))?;
        } 

       if self.is_at_end() && self.previous().ty != TokenType::SquareBracketClose {
           Err(ParseError{ message: String::from("Error in Json Array") })
       } else {
           Ok(JsonValue::Array { content: result})
       }
    }
}

