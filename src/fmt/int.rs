use std::fmt::{Binary, Display, LowerHex, Octal, UpperHex};
use std::num::ParseIntError;
use std::str::FromStr;

use super::{parse_width, ParseError};

// I could have used the crate 'num', but I do not wanted to add to many dependencies!
pub trait Int:
  Copy + FromStr<Err = ParseIntError> + Binary + Octal + LowerHex + UpperHex + Display
{
}

impl Int for u8 {}
impl Int for u16 {}
impl Int for u32 {}
impl Int for u64 {}
impl Int for i8 {}
impl Int for i16 {}
impl Int for i32 {}
impl Int for i64 {}

#[derive(Eq, PartialEq, Debug)]
pub enum IntFormat {
  Decimal {
    // %+010d
    /// Flag telling if the sign '+' sign must be prepended to the value.
    /// The default value is `false`.
    sign: bool,
    /// Flag telling if '0' instead of paces must be prepended to the value.
    /// The default value is `false`.
    zpad: bool,
    /// Width of the ASCII serialization, if any.
    width: Option<u8>,
  },
  Binary {
    width: Option<u8>,
  }, // %10b => 0b
  Octal {
    width: Option<u8>,
  }, // %10o => 0o
  HexaLow {
    width: Option<u8>,
  }, // %10x => 0x
  HexaUpp {
    width: Option<u8>,
  }, // %10X => 0X
}

impl ToString for IntFormat {
  fn to_string(&self) -> String {
    match &self {
      &IntFormat::Decimal { sign, zpad, width } => format!(
        "%{}{}{}d",
        if *sign { "+" } else { "" },
        if *zpad { "0" } else { "" },
        if let Some(w) = width {
          w.to_string()
        } else {
          "".to_string()
        },
      ),
      &IntFormat::Binary { width: None } => format!("%b"),
      &IntFormat::Binary { width: Some(w) } => format!("%0{}b", w),
      &IntFormat::Octal { width: None } => format!("%o"),
      &IntFormat::Octal { width: Some(w) } => format!("%0{}o", w),
      &IntFormat::HexaLow { width: None } => format!("%x"),
      &IntFormat::HexaLow { width: Some(w) } => format!("%0{}x", w),
      &IntFormat::HexaUpp { width: None } => format!("%X"),
      &IntFormat::HexaUpp { width: Some(w) } => format!("%0{}X", w),
    }
  }
}

impl IntFormat {
  /// Expects `%+?0?w?d` or `%w[boxX]` with `w=[1-9][0-9]*`
  pub fn parse(s: &str) -> Result<Self, ParseError> {
    let b = s.as_bytes();
    match b {
      [b'%', b'+', b'0', .., b'd'] => Ok(IntFormat::Decimal {
        sign: true,
        zpad: true,
        width: parse_width(&s[3..s.len() - 1])?,
      }),
      [b'%', b'+', .., b'd'] => Ok(IntFormat::Decimal {
        sign: true,
        zpad: false,
        width: parse_width(&s[2..s.len() - 1])?,
      }),
      [b'%', b'0', .., b'd'] => Ok(IntFormat::Decimal {
        sign: false,
        zpad: true,
        width: parse_width(&s[2..s.len() - 1])?,
      }),
      [b'%', .., b'd'] => Ok(IntFormat::Decimal {
        sign: false,
        zpad: false,
        width: parse_width(&s[1..s.len() - 1])?,
      }),
      [b'%', .., b'b'] => Ok(IntFormat::Binary {
        width: parse_width(&s[1..s.len() - 1])?,
      }),
      [b'%', .., b'o'] => Ok(IntFormat::Octal {
        width: parse_width(&s[1..s.len() - 1])?,
      }),
      [b'%', .., b'x'] => Ok(IntFormat::HexaLow {
        width: parse_width(&s[1..s.len() - 1])?,
      }),
      [b'%', .., b'X'] => Ok(IntFormat::HexaUpp {
        width: parse_width(&s[1..s.len() - 1])?,
      }),
      _ => Err(ParseError::ParseFmtError(format!(
        "Format '{}' must start with '%' and end with one of [dboxX].",
        s
      ))),
    }
  }

  pub fn format<I: Int>(&self, v: I) -> String {
    match &self {
      &IntFormat::Decimal {
        sign: false,
        zpad: _,
        width: None,
      } => format!("{}", &v), // No padding since no width
      &IntFormat::Decimal {
        sign: true,
        zpad: _,
        width: None,
      } => format!("{:+}", &v), // No padding since no width
      &IntFormat::Decimal {
        sign: false,
        zpad: false,
        width: Some(w),
      } => format!("{:width$}", &v, width = *w as usize),
      &IntFormat::Decimal {
        sign: true,
        zpad: false,
        width: Some(w),
      } => format!("{:+width$}", &v, width = *w as usize),
      &IntFormat::Decimal {
        sign: false,
        zpad: true,
        width: Some(w),
      } => format!("{:0width$}", &v, width = *w as usize),
      &IntFormat::Decimal {
        sign: true,
        zpad: true,
        width: Some(w),
      } => format!("{:+0width$}", &v, width = *w as usize),
      &IntFormat::Binary { width: None } => format!("0b{:b}", &v),
      &IntFormat::Binary { width: Some(w) } => format!("{:#0width$b}", &v, width = *w as usize),
      &IntFormat::Octal { width: None } => format!("{:#o}", &v),
      &IntFormat::Octal { width: Some(w) } => format!("{:#0width$o}", &v, width = *w as usize),
      &IntFormat::HexaLow { width: None } => format!("{:#x}", &v),
      &IntFormat::HexaLow { width: Some(w) } => format!("{:#0width$x}", &v, width = *w as usize),
      &IntFormat::HexaUpp { width: None } => format!("{:#X}", &v),
      &IntFormat::HexaUpp { width: Some(w) } => format!("{:#0width$X}", &v, width = *w as usize),
    }
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_parse() {
    assert_eq!(
      IntFormat::parse("%d").unwrap(),
      IntFormat::Decimal {
        sign: false,
        zpad: false,
        width: None
      }
    );
    assert_eq!(
      IntFormat::parse("%+d").unwrap(),
      IntFormat::Decimal {
        sign: true,
        zpad: false,
        width: None
      }
    );
    assert_eq!(
      IntFormat::parse("%0d").unwrap(),
      IntFormat::Decimal {
        sign: false,
        zpad: true,
        width: None
      }
    );
    assert_eq!(
      IntFormat::parse("%+0d").unwrap(),
      IntFormat::Decimal {
        sign: true,
        zpad: true,
        width: None
      }
    );
    assert_eq!(
      IntFormat::parse("%129d").unwrap(),
      IntFormat::Decimal {
        sign: false,
        zpad: false,
        width: Some(129)
      }
    );
    assert_eq!(
      IntFormat::parse("%+129d").unwrap(),
      IntFormat::Decimal {
        sign: true,
        zpad: false,
        width: Some(129)
      }
    );
    assert_eq!(
      IntFormat::parse("%0129d").unwrap(),
      IntFormat::Decimal {
        sign: false,
        zpad: true,
        width: Some(129)
      }
    );
    assert_eq!(
      IntFormat::parse("%+0129d").unwrap(),
      IntFormat::Decimal {
        sign: true,
        zpad: true,
        width: Some(129)
      }
    );

    assert_eq!(
      IntFormat::parse("%b").unwrap(),
      IntFormat::Binary { width: None }
    );
    assert_eq!(
      IntFormat::parse("%1b").unwrap(),
      IntFormat::Binary { width: Some(1) }
    );

    assert_eq!(
      IntFormat::parse("%o").unwrap(),
      IntFormat::Octal { width: None }
    );
    assert_eq!(
      IntFormat::parse("%27o").unwrap(),
      IntFormat::Octal { width: Some(27) }
    );

    assert_eq!(
      IntFormat::parse("%x").unwrap(),
      IntFormat::HexaLow { width: None }
    );
    assert_eq!(
      IntFormat::parse("%9x").unwrap(),
      IntFormat::HexaLow { width: Some(9) }
    );

    assert_eq!(
      IntFormat::parse("%X").unwrap(),
      IntFormat::HexaUpp { width: None }
    );
    assert_eq!(
      IntFormat::parse("%010X").unwrap(),
      IntFormat::HexaUpp { width: Some(10) }
    );
  }

  #[test]
  fn test_format() {
    assert_eq!(
      IntFormat::parse("%d").unwrap().format(17),
      String::from("17")
    );
    assert_eq!(
      IntFormat::parse("%+d").unwrap().format(17),
      String::from("+17")
    );
    assert_eq!(
      IntFormat::parse("%0d").unwrap().format(17),
      String::from("17")
    );
    assert_eq!(
      IntFormat::parse("%+0d").unwrap().format(17),
      String::from("+17")
    );
    assert_eq!(
      IntFormat::parse("%5d").unwrap().format(17),
      String::from("   17")
    );
    assert_eq!(
      IntFormat::parse("%+5d").unwrap().format(17),
      String::from("  +17")
    );
    assert_eq!(
      IntFormat::parse("%05d").unwrap().format(17),
      String::from("00017")
    );
    assert_eq!(
      IntFormat::parse("%+05d").unwrap().format(17),
      String::from("+0017")
    );

    assert_eq!(
      IntFormat::parse("%b").unwrap().format(17),
      String::from("0b10001")
    );
    assert_eq!(
      IntFormat::parse("%10b").unwrap().format(17),
      String::from("0b00010001")
    );

    assert_eq!(
      IntFormat::parse("%o").unwrap().format(17),
      String::from("0o21")
    );
    assert_eq!(
      IntFormat::parse("%6o").unwrap().format(17),
      String::from("0o0021")
    );

    assert_eq!(
      IntFormat::parse("%x").unwrap().format(17),
      String::from("0x11")
    );
    assert_eq!(
      IntFormat::parse("%6x").unwrap().format(17),
      String::from("0x0011")
    );

    assert_eq!(
      IntFormat::parse("%X").unwrap().format(17),
      String::from("0x11")
    );
    assert_eq!(
      IntFormat::parse("%010X").unwrap().format(17),
      String::from("0x00000011")
    );

    // Negative sign

    assert_eq!(
      IntFormat::parse("%d").unwrap().format(-17),
      String::from("-17")
    );
    assert_eq!(
      IntFormat::parse("%+d").unwrap().format(-17),
      String::from("-17")
    );
    assert_eq!(
      IntFormat::parse("%0d").unwrap().format(-17),
      String::from("-17")
    );
    assert_eq!(
      IntFormat::parse("%+0d").unwrap().format(-17),
      String::from("-17")
    );
    assert_eq!(
      IntFormat::parse("%5d").unwrap().format(-17),
      String::from("  -17")
    );
    assert_eq!(
      IntFormat::parse("%+5d").unwrap().format(-17),
      String::from("  -17")
    );
    assert_eq!(
      IntFormat::parse("%05d").unwrap().format(-17),
      String::from("-0017")
    );
    assert_eq!(
      IntFormat::parse("%+05d").unwrap().format(-17),
      String::from("-0017")
    );

    assert_eq!(
      IntFormat::parse("%b").unwrap().format(-17),
      String::from("0b11111111111111111111111111101111")
    );
    assert_eq!(
      IntFormat::parse("%36b").unwrap().format(-17),
      String::from("0b0011111111111111111111111111101111")
    );

    assert_eq!(
      IntFormat::parse("%o").unwrap().format(-17),
      String::from("0o37777777757")
    );
    assert_eq!(
      IntFormat::parse("%16o").unwrap().format(-17),
      String::from("0o00037777777757")
    );

    assert_eq!(
      IntFormat::parse("%x").unwrap().format(-17),
      String::from("0xffffffef")
    );
    assert_eq!(
      IntFormat::parse("%12x").unwrap().format(-17),
      String::from("0x00ffffffef")
    );

    assert_eq!(
      IntFormat::parse("%X").unwrap().format(-17),
      String::from("0xFFFFFFEF")
    );
    assert_eq!(
      IntFormat::parse("%012X").unwrap().format(-17),
      String::from("0x00FFFFFFEF")
    );
  }
}
