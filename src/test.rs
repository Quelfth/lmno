
use crate::{Value::{self, Empty, Integer}};

fn parse(src: &str) -> Value {
    crate::parse(src).unwrap()
}

const TRUE: Value = Value::Bool(true);
const FALSE: Value = Value::Bool(false);

macro_rules! list {
    ($($values:tt)*) => {
        Value::List(vec![$($values)*])
    }
}

macro_rules! assert_parse {
    ($($lits:literal)* => $b:expr) => {
        assert_eq!(parse(concat!($($lits,)*)), $b)
    }
}

#[test]
fn test_empty() {
    assert_parse!("" => Empty);
}

#[test]
fn test_bool() {
    assert_parse!("= true" => list![TRUE]);
    assert_parse!("= false" => list![FALSE]);
}

#[test]
fn test_integer() {
    assert_parse!("= 3" => list![Integer(3)]);
    assert_parse!("= -200" => list![Integer(-200)]);
    assert_parse!("= 1e+3" => list![Integer(1000)]);
    assert_parse!("= 0xA" => list![Integer(0xA)]);
    assert_parse!("= 0xEe+3" => list![Integer(0xE000)]);
}
