use std::option::Option;


#[derive(Debug)]
pub struct Tokenizer {
    current_pos: usize,
    start: usize,
    source: Vec<u8>,
    tokens: Vec<Token>
}


#[derive(Debug, Clone)]
pub struct Token {
     pub ty: TokenType,
     pub literal: Option<Value>,
     pub lexeme: String,
}

#[derive(Debug, Clone)]
pub enum Value {
    String(String),
    Boolean(bool),
    Number(f64)
}

#[derive(Debug, Clone, PartialEq)]
pub enum TokenType {
    CurlyBraceOpen,
    CurlyBraceClose,
    Comma,
    Colon, 
    String,
    Number,
    SquareBracketOpen,
    SquareBracketClose,
    True,
    False,
    Null,
    Eof
} 



impl Tokenizer {

    pub fn new(json_string: String) -> Self {
        Tokenizer {
            current_pos: 0,
            start: 0,
            source: json_string.into_bytes(),
            tokens: Vec::new()
        }
    }

    pub fn scan_tokens(&mut self) -> &Vec<Token> {
        while !self.is_at_end() {
            self.start = self.current_pos;
            self.scan_token();
        }
        self.tokens.push(Token { ty: TokenType::Eof, lexeme: String::new(), literal: None });
        &self.tokens
    }

   pub fn scan_token(&mut self) {
       let current_byte = self.advance().unwrap();
       let current_char = current_byte as char;

       match current_char {
           '{' => self.add_token(TokenType::CurlyBraceOpen),
           '}' => self.add_token(TokenType::CurlyBraceClose),
           '[' => self.add_token(TokenType::SquareBracketOpen), 
           ']' => self.add_token(TokenType::SquareBracketClose),
           ',' => self.add_token(TokenType::Comma),
           ':' => self.add_token(TokenType::Colon),
           '"' => self.string(),
           ' ' => {},
           '\r' => {},
           '\n' => {},
           '\t' => {},
           _ => {
               if current_char.is_ascii_digit() {
                   self.number();
               } else if current_char.is_alphabetic() {
                   self.keyword();
               } else {
                   // Error 
                   println!("Error this JSON document is invalid");
               }
           }
       }
   }

   fn advance(&mut self) -> Option<u8> {
       let val = self.source.get(self.current_pos);
       self.current_pos += 1;

       assert!(val.is_some());
       val.copied()
   }

   fn add_token(&mut self, ty: TokenType) {
       self.add_token_full(ty, None)
   }

   fn add_token_full(&mut self,  ty: TokenType,val: Option<Value>) {
       let text_bytes = &self.source[self.start..self.current_pos];
       let text = String::from(String::from_utf8_lossy(text_bytes));

       self.tokens.push(Token { ty, literal: val, lexeme: text});
   }

   fn peek(&mut self) -> char {
       if self.is_at_end() {
           return '\0';
       }

      let bt = self.source.get(self.current_pos).unwrap();
      *bt as char
   }

   fn next_peek(&mut self) -> char {
       if self.current_pos + 1 >= self.source.len() {
           return '\0';
       }

       let b = self.source.get(self.current_pos + 1).unwrap();
       *b as char
   }

   fn is_at_end(&mut self) -> bool {
       self.current_pos >= self.source.len()
   }

   fn string(&mut self) {
       while self.peek() != '"' && !self.is_at_end() {
           self.advance();
       }

       if self.is_at_end() {
           // Report error here
           return;
       }

       self.advance();
       let value = String::from(String::from_utf8_lossy(&self.source[self.start+1..self.current_pos-1]));
       self.add_token_full(TokenType::String, Some(Value::String(value)));
   }

   //TODO: Implement integer detection and support
   fn number(&mut self) {
       while self.peek().is_ascii_digit() {
           self.advance();
       }

       if self.peek() == '.' && self.next_peek().is_ascii_digit() {
           self.advance();
       } else if self.peek().eq_ignore_ascii_case(&'e') {
           self.advance();
           if self.peek() == '-' {
               self.advance();
           }
       }

       while self.peek().is_ascii_digit() {
           self.advance();
       }

       let text = String::from(String::from_utf8_lossy(&self.source[self.start..self.current_pos]));
       println!("{}", text);
       let value = text.parse::<f64>().unwrap();

       self.add_token_full(TokenType::Number, Some(Value::Number(value)));
   }

   fn keyword(&mut self) {
      while self.peek().is_alphabetic() {
          self.advance();
      }

      let text = String::from(String::from_utf8_lossy(&self.source[self.start..self.current_pos]));
      if text.to_lowercase() == "true" {
          self.add_token_full(TokenType::True, Some(Value::Boolean(true)));
      } else if text.to_lowercase() == "false" {
          self.add_token_full(TokenType::False, Some(Value::Boolean(false)));
      } else if text.to_lowercase() == "null" {
          self.add_token_full(TokenType::Null, None);
      }
   }
}
