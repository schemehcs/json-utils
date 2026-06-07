use std::{iter::Peekable, str::CharIndices};

#[derive(Debug)]
pub enum Json {
    Object(Object),
    Array(Array),
    String(JString),
    Number(Number),
    Boolean(bool),
    Null,
}

#[derive(Debug)]
pub struct Object {
    pub members: Vec<Member>,
}

#[derive(Debug)]
pub struct Array {
    pub elements: Vec<Json>,
}

#[derive(Debug)]
pub struct Member {
    pub key: JString,
    pub value: Json,
}

#[derive(Debug)]
pub struct JString {
    pub characters: Vec<char>,
}

impl JString {
    pub fn to_jstring(&self) -> String {
        let mut res = String::from("\"");
        res.extend(self.characters.iter());
        res.push('"');
        res
    }
}

#[derive(Debug)]
pub struct Number {
    pub integer: String,
    pub fraction: Option<String>,
    pub exponent: Option<String>,
}

pub struct Parser<'a> {
    cursor: Peekable<CharIndices<'a>>,
}

impl<'a> Parser<'a> {
    pub fn new(input: &'a str) -> Self {
        Parser {
            cursor: input.char_indices().peekable(),
        }
    }

    pub fn parse(&mut self) -> Result<Json, String> {
        self.consume_ws();
        let json: Json = self.parse_value()?;
        self.consume_ws();
        match self.cursor.next() {
            Some((i, c)) => Err(format!("invalid end of file {} {}", i, c)),
            None => Ok(json),
        }
    }

    fn drop_next(&mut self) {
        self.cursor.next();
    }

    fn peek_index(&mut self) -> Option<(usize, char)> {
        self.cursor.peek().copied()
    }

    fn peek(&mut self) -> Option<char> {
        self.cursor.peek().map(|(_, c)| *c)
    }

    fn next_index(&mut self) -> Option<(usize, char)> {
        self.cursor.next()
    }

    fn matches(&mut self, pat: &str) -> Result<(), String> {
        for pc in pat.chars() {
            if let Some((i, c)) = self.next_index() {
                if c != pc {
                    return Err(format!("mismatch expect {} != idx{}: {}", pc, i, c));
                }
            } else {
                return Err(format!("mismatch expect {} != EOI", pc));
            }
        }
        Ok(())
    }

    fn parse_element(&mut self) -> Result<Json, String> {
        self.consume_ws();
        let r = self.parse_value()?;
        self.consume_ws();
        Ok(r)
    }

    fn parse_value(&mut self) -> Result<Json, String> {
        if let Some((i, c)) = self.next_index() {
            match c {
                '{' => Ok(Json::Object(self.parse_object()?)),
                '[' => Ok(Json::Array(self.parse_array()?)),
                '"' => Ok(Json::String(self.parse_string()?)),
                't' => {
                    self.matches("rue")?;
                    Ok(Json::Boolean(true))
                }
                'f' => {
                    self.matches("alse")?;
                    Ok(Json::Boolean(false))
                }
                'n' => {
                    self.matches("ull")?;
                    Ok(Json::Null)
                }
                '0'..='9' | '-' => Ok(Json::Number(self.parse_number(c)?)),
                _ => Err(format!(
                    "invalid Value, unexpected character idx:{}={}",
                    i, c
                )),
            }
        } else {
            Err(String::from("Expect Value but EOI reached"))
        }
    }

    fn expect(&mut self, ec: char) -> Result<(), String> {
        if let Some((i, c)) = self.next_index() {
            if c == ec {
                Ok(())
            } else {
                Err(format!("expect character {} but idx:{}={} found", ec, i, c))
            }
        } else {
            Err(format!("expect character {} but EOI reached", ec))
        }
    }

    fn parse_member(&mut self, prefix_consumed: bool) -> Result<Member, String> {
        if !prefix_consumed {
            self.consume_ws();
            self.expect('"')?;
        }
        let key = self.parse_string()?;
        self.consume_ws();
        self.expect(':')?;
        let value = self.parse_element()?;
        Ok(Member { key, value })
    }

    fn parse_object(&mut self) -> Result<Object, String> {
        let mut members = Vec::new();
        self.consume_ws();
        while let Some((i, c)) = self.next_index() {
            match c {
                '}' => return Ok(Object { members }),
                '"' => {
                    let member = self.parse_member(true)?;
                    members.push(member);
                }
                ',' => {
                    if members.is_empty() {
                        return Err(format!("leading ',' found in object context idx:{}", i));
                    }
                    let member = self.parse_member(false)?;
                    members.push(member);
                }
                _ => return Err(format!("unexpected object content at idx-{}:{}", i, c)),
            }
        }
        Err(String::from("unexpected EOI in object parsing"))
    }

    fn parse_array(&mut self) -> Result<Array, String> {
        let mut elements = Vec::new();
        self.consume_ws();
        while let Some((i, c)) = self.peek_index() {
            match c {
                ']' => {
                    self.drop_next();
                    return Ok(Array { elements });
                }
                ',' => {
                    if elements.is_empty() {
                        return Err(format!("leading ',' found in array context idx:{}", i));
                    }
                    self.drop_next();
                    elements.push(self.parse_element()?);
                }
                _ => elements.push(self.parse_element()?),
            }
        }
        Err(String::from("unexpected EOI in array context"))
    }

    fn parse_string(&mut self) -> Result<JString, String> {
        let mut characters = Vec::new();
        while let Some((i, c)) = self.next_index() {
            match c {
                '"' => return Ok(JString { characters }),
                '\\' => {
                    characters.push('\\');
                    match self.next_index() {
                        Some((ei, ec)) => match ec {
                            '"' | '\\' | '/' | 'b' | 'f' | 'n' | 'r' | 't' => characters.push(ec),
                            'u' => {
                                for _ in 0..4 {
                                    match self.next_index() {
                                        Some((hi, hc)) => match hc {
                                            '0'..='9' | 'A'..='F' | 'a'..='f' => {
                                                characters.push(hc);
                                            }
                                            _ => {
                                                return Err(format!(
                                                    "unexpected hex idx:{}={}",
                                                    hi, hc
                                                ));
                                            }
                                        },
                                        _ => return Err(String::from("unexpected hex EOI")),
                                    }
                                }
                            }
                            _ => return Err(format!("invalid escape idx: idx:{}={}", ei, ec)),
                        },
                        None => return Err(String::from("unexpected EOI in escape context")),
                    }
                }
                '\u{0020}'..='\u{10FFFF}' => characters.push(c),
                _ => return Err(format!("invalid char idx:{}={}", i, c)),
            }
        }
        Err(String::from("in string context but unexpected EOI"))
    }

    fn parse_number(&mut self, prefix: char) -> Result<Number, String> {
        let integer = self.parse_integer(prefix)?;
        let mut number = Number {
            integer,
            fraction: None,
            exponent: None,
        };

        while let Some((_i, c)) = self.peek_index() {
            match c {
                '.' => {
                    self.drop_next();
                    number.fraction = Some(self.parse_digits(None, false)?);
                }
                'E' | 'e' => {
                    self.drop_next();
                    if let Some(ec) = self.peek() {
                        let exponent = match ec {
                            '+' | '-' => {
                                self.drop_next();
                                self.parse_digits(Some(ec), false)?
                            }
                            _ => self.parse_digits(None, false)?,
                        };
                        number.exponent = Some(exponent);
                    } else {
                        return Err(String::from("invalid exponent context EOI"));
                    }
                }
                _ => return Ok(number),
            }
        }
        Ok(number)
    }

    fn parse_integer(&mut self, prefix: char) -> Result<String, String> {
        match prefix {
            '0' => Ok(String::from("0")),
            '1'..='9' => {
                let mut integer_str = String::new();
                integer_str.push(prefix);
                Ok(self.parse_digits(Some(prefix), true)?)
            }
            '-' => {
                if let Some((i, c)) = self.next_index() {
                    match c {
                        '0' => Ok(String::from("0")),
                        '1'..'9' => {
                            let nums = self.parse_digits(Some(c), true)?;
                            Ok(format!("-{}", nums))
                        }
                        _ => Err(format!("unexpected integer context idx:{}={}", i, c)),
                    }
                } else {
                    Err(String::from("-EOI found"))
                }
            }
            _ => Err(format!("unexpected integer prefix {}", prefix)),
        }
    }

    fn parse_digits(&mut self, prefix: Option<char>, allow_empty: bool) -> Result<String, String> {
        let mut digits_str = String::new();
        if let Some(prx) = prefix {
            digits_str.push(prx);
        }
        while let Some(c) = self.peek() {
            match c {
                '0'..='9' => {
                    self.drop_next();
                    digits_str.push(c);
                }
                _ => break,
            }
        }
        if !allow_empty && digits_str.is_empty() {
            Err(String::from("expect digits but nothing found"))
        } else {
            Ok(digits_str)
        }
    }

    fn consume_ws(&mut self) {
        while let Some((_, c)) = self.cursor.peek() {
            match c {
                '\u{0020}' | '\u{000A}' | '\u{000D}' | '\u{0009}' => {
                    self.cursor.next();
                }
                _ => {
                    return;
                }
            }
        }
    }
}
