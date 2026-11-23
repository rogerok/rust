pub mod chain;
pub mod forge;
pub mod meteo;

pub fn safe_divide(dividend: i64, divisor: i64) -> Result<i64, String> {
    match divisor {
        0 => Err(String::from("Err")),
        _ => {
            if let Some(res) = dividend.checked_div(divisor) {
                Ok(res)
            } else {
                Err(String::from("Err"))
            }
        }
    }
}

pub fn parse_age(input: &str) -> Result<u8, String> {
    let age = input.trim().parse::<u8>();

    match age {
        Ok(n) => {
            if (1..=120).contains(&n) {
                Ok(n)
            } else {
                Err(String::from("Err"))
            }
        }
        _ => Err(String::from("Err")),
    }
}

pub fn nth_word(text: &str, index: usize) -> Result<String, String> {
    match text.split_whitespace().nth(index) {
        Some(w) => Ok(String::from(w)),
        None => Err(String::from("Error")),
    }
}
