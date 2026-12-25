use std::collections::HashMap;

use crate::{
    Error,
    Value,
    line::LmnoLines,
    header::HeaderValue,
    scalar::{
        parse_raw_string,
        parse_string,
    },
};

pub fn parse(src: &str) -> Result<Value, Error> {

    #[derive(Default)]
    enum Collection {
        #[default]
        Empty,
        List(Vec<Value>),
        Map(HashMap<String, Value>),
        String {
            quoted: bool,
            string: String,
        },
        Single(Value),
    }

    impl Collection {
        fn into_value(self) -> Value {
            match self {
                Collection::Empty => Value::Empty,
                Collection::List(values) => Value::List(values),
                Collection::Map(hash_map) => Value::Map(hash_map),
                Collection::String { string, .. } => Value::String(string),
                Collection::Single(value) => value,
            }
        }

        fn insert(&mut self, key: Option<String>, value: Value) -> Result<(), Error> {
            match self {
               Collection::Empty => {
                   if let Some(key) = key {
                       let mut map = HashMap::new();
                       map.insert(key, value);
                       *self = Collection::Map(map);
                   } else {
                       *self = Collection::List(vec![value]);
                   }
               },
               Collection::List(list) => {
                   if key.is_some() {
                       return Err(Error::MismatchedEntry)
                   }
                   list.push(value);
               },
               Collection::Map(map) => {
                   let Some(key) = key else {
                       return Err(Error::MismatchedEntry)
                   };
                   map.insert(key, value);
               },
               Collection::Single(_) => {
                   return Err(Error::ValueInScalar)
               }
               _ => panic!("cannot insert into a string collection"),
            };
            Ok(())
        }
    }

    #[derive(Default)]
    struct StackFrame {
        indent: Option<usize>,
        key: Option<String>,
        value: Collection,
    }

    let mut stack = Vec::new();
    stack.push(StackFrame::default());

    for line in LmnoLines::new(src) {
        let line = line?;
        while stack.last().unwrap().indent.is_some_and(|i| line.indent <= i) {
             let StackFrame{ key, value, .. } = stack.pop().unwrap();
             stack.last_mut().unwrap().value.insert(key, value.into_value())?;
        }
        if let StackFrame { value: Collection::String { quoted, string }, .. } = stack.last_mut().unwrap() {
            if *quoted {
                match line.text.chars().next().unwrap() {
                    '"' => {
                        let (content, rest) = parse_string(line.text)?;
                        if !rest.starts_with('#') {
                            return Err(Error::TrailingContent);
                        }
                        string.push_str(&content);
                    }
                    '\'' => {
                        let (content, rest) = parse_raw_string(line.text)?;
                        if !rest.starts_with('#') {
                            return Err(Error::TrailingContent);
                        }
                        string.push_str(&content);
                    }
                    _ => return Err(Error::InvalidLiteral),
                }
            } else {
                string.push_str(line.text);
            }
            continue;
        }

        let header = line.parse_header()?;

        stack.push(StackFrame {
            indent: Some(line.indent),
            key: header.key,
            value: match header.value {
                None => Collection::Empty,
                Some(HeaderValue::String { quoted, text }) => Collection::String { quoted, string: text },
                Some(value) => Collection::Single(value.into_value()),
            },
        });
    }

    while stack.last().unwrap().indent.is_some() {
         let StackFrame { key, value, .. } = stack.pop().unwrap();
         stack.last_mut().unwrap().value.insert(key, value.into_value())?;
    }

    Ok(stack.pop().unwrap().value.into_value())
}
