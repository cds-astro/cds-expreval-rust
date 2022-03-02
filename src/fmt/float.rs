
use std::str::FromStr;
use std::fmt::{Display, LowerExp, UpperExp};
use std::num::ParseFloatError;

use libc::{c_char, size_t};

use super::{ParseError, parse_width_and_prec};

pub trait Float: Copy + Display +  LowerExp + UpperExp + PartialEq + PartialOrd + FromStr<Err=ParseFloatError> {}

impl Float for f32 {}
impl Float for f64 {}

#[derive(Eq, PartialEq, Debug)]
pub enum FloatFormat {
  Decimal {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    sign: bool,
    /// Flag telling if '0' instead of paces must be prepended to the ASCII serialization.
    zpad: bool,
    width: Option<u8>,
    precision: Option<u8>
  },
  ScientificUpp {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    // Remark: here we do not use the zero-padding since the lenght (excluding the sign) must be the same
    sign: bool,
    width: Option<u8>,
    precision: Option<u8>,
  },
  ScientificLow {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    // Remark: here we do not use the zero-padding since the lenght (excluding the sign) must be the same
    sign: bool,
    width: Option<u8>,
    precision: Option<u8>,
  },
  /// The engineer notation is often used because is allow for a compact representation, while
  /// ensuring a easy reading of values which are not too small nor too large.
  EngineerUpp {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    sign: bool,
    width: Option<u8>,
    precision: Option<u8>,
  },
  EngineerLow {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    sign: bool,
    width: Option<u8>,
    precision: Option<u8>,
  },
}

impl ToString for FloatFormat {
  fn to_string(&self) -> String {
    match &self {
      FloatFormat::Decimal{ sign, zpad, width, precision: None} => {
        format!(
          "%{}{}{}f",
          if *sign { "+" } else { "" },
          if *zpad { "0" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
        )
      },
      FloatFormat::Decimal{ sign, zpad, width, precision: Some(prec)} => {
        format!(
          "%{}{}{}.{}f",
          if *sign { "+" } else { "" },
          if *zpad { "0" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
          prec
        )
      },
      FloatFormat::ScientificLow{ sign, width, precision: None} => {
        format!(
          "%{}{}e",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
        )
      },
      FloatFormat::ScientificLow{ sign, width, precision: Some(prec)} => {
        format!(
          "%{}{}.{}e",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
          prec
        )
      },
      FloatFormat::ScientificUpp{ sign, width, precision: None} => {
        format!(
          "%{}{}E",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
        )
      },
      FloatFormat::ScientificUpp{ sign, width, precision: Some(prec)} => {
        format!(
          "%{}{}.{}E",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
          prec
        )
      },
      FloatFormat::EngineerLow{ sign, width, precision: None} => {
        format!(
          "%{}{}g",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
        )
      },
      FloatFormat::EngineerLow{ sign, width, precision: Some(prec)} => {
        format!(
          "%{}{}.{}g",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
          prec
        )
      },
      FloatFormat::EngineerUpp{ sign, width, precision: None} => {
        format!(
          "%{}{}G",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
        )
      },
      FloatFormat::EngineerUpp{ sign, width, precision: Some(prec)} => {
        format!(
          "%{}{}.{}G",
          if *sign { "+" } else { "" },
          if let Some(width) = width { width.to_string() } else { String::from("") },
          prec
        )
      },
    }
  }
}

// Size max of a formatted string.
// Max significant digit for f64 = 16-18, + exponent (5 chars max) + sign = 24
// Thus 50 should be more than enough
const OUT_STR_MAX_SIZE: size_t = 50;

// For the engineer notation, see https://github.com/rust-lang/rfcs/issues/844
// This macro is inspired by the code from https://crates.io/crates/gpoint
macro_rules! libc_fmt {
  ($fmt_str:expr, $val:expr) => {{
      let out_str = [0u8; OUT_STR_MAX_SIZE];
      let mut fmt_str = $fmt_str.as_bytes().to_vec();
      fmt_str.push(0); // very important to end with char '\0' !
      let n_chars = unsafe {
        libc::snprintf(
          out_str.as_ptr() as *mut c_char, OUT_STR_MAX_SIZE,
          fmt_str.as_ptr() as *const c_char,
          $val
        )
      };
      if n_chars < 0 || n_chars >= OUT_STR_MAX_SIZE as i32 {
        String::from("#undef")
      } else {
        unsafe { String::from(std::str::from_utf8_unchecked(&out_str[..n_chars as usize])) }
      }
  }};
}

impl FloatFormat {

  /// Expects `%+?0?w?.p?f` or `%+?w?.p?[eg]` with `w=[1-9][0-9]*`
  pub fn parse(s: &str) -> Result<Self, ParseError> {
    let b = s.as_bytes();
    match b {
      [b'%', b'+', b'0', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[3..s.len() - 1])?;
        Ok(FloatFormat::Decimal{ sign: true, zpad: true, width, precision })
      },
      [b'%', b'+', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::Decimal{ sign: true, zpad: false, width, precision })
      },
      [b'%', b'0', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::Decimal{ sign: false, zpad: true, width, precision })
      },
      [b'%', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::Decimal{ sign: false, zpad: false, width, precision })
      },
      // Scientific Low
      [b'%', b'+', .., b'e'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::ScientificLow { sign: true, width, precision })
      },
      [b'%', .., b'e'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::ScientificLow { sign: false, width, precision })
      },
      // Scientific Upper
      [b'%', b'+', .., b'E'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::ScientificUpp { sign: true, width, precision })
      },
      [b'%', .., b'E'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::ScientificUpp { sign: false, width, precision })
      },
      // Engineer Low
      [b'%', b'+', .., b'g'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::EngineerLow { sign: true, width, precision })
      },
      [b'%', .., b'g'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::EngineerLow { sign: false, width, precision })
      },
      // Engineer upp
      [b'%', b'+', .., b'G'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::EngineerUpp { sign: true, width, precision })
      },
      [b'%', .., b'G'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::EngineerUpp { sign: false, width, precision })
      },
      _ => Err(ParseError::ParseFmtError(format!("Format '{}' must start with '%' and end with one of [feEgG].", s)))
    }
  }

  pub fn format<F: Float>(&self, v: F) -> String
    // where
    //   GPoint<F>: std::fmt::Display
  {
    match &self {
      FloatFormat::Decimal{ sign: false, zpad: _, width: None, precision: None } => 
        format!("{}", &v),
      FloatFormat::Decimal{ sign: true,  zpad: _, width: None, precision: None } => 
        format!("{:+}", &v),
      FloatFormat::Decimal{ sign: false, zpad: _, width: None, precision: Some(precision) } => 
        format!("{:.prec$}", &v, prec = *precision as usize),
      FloatFormat::Decimal{ sign: true,  zpad: _, width: None, precision: Some(precision) } => 
        format!("{:+.prec$}", &v, prec = *precision as usize),
      FloatFormat::Decimal{ sign: false, zpad: false, width: Some(width), precision: None } => 
        format!("{:width$}", &v, width = *width as usize),
      FloatFormat::Decimal{ sign: true,  zpad: false, width: Some(width), precision: None } => 
        format!("{:+width$}", &v, width = *width as usize),
      FloatFormat::Decimal{ sign: false, zpad: true, width: Some(width), precision: None } => 
        format!("{:0width$}", &v, width = *width as usize),
      FloatFormat::Decimal{ sign: true,  zpad: true, width: Some(width), precision: None } => 
        format!("{:+0width$}", &v, width = *width as usize),
      FloatFormat::Decimal{ sign: false, zpad: false, width: Some(width), precision: Some(precision) } => 
        format!("{:width$.prec$}", &v, width = *width as usize, prec = *precision as usize),
      FloatFormat::Decimal{ sign: true,  zpad: false, width: Some(width), precision: Some(precision) } => 
        format!("{:+width$.prec$}", &v, width = *width as usize, prec = *precision as usize),
      FloatFormat::Decimal{ sign: false, zpad: true, width: Some(width), precision: Some(precision) } => 
        format!("{:0width$.prec$}", &v, width = *width as usize, prec = *precision as usize),
      FloatFormat::Decimal{ sign: true,  zpad: true, width: Some(width), precision: Some(precision) } => 
        format!("{:+0width$.prec$}", &v, width = *width as usize, prec = *precision as usize),
      
      FloatFormat::ScientificUpp{ sign: false, width: None, precision: None} => 
        format!("{:E}", &v),
      FloatFormat::ScientificUpp{ sign: false, width: Some(width), precision: None} => 
        format!("{:width$E}", &v, width = *width as usize),
      FloatFormat::ScientificUpp{ sign: false, width: None, precision: Some(precision)} => 
        format!("{:.prec$E}", &v, prec = *precision as usize),
      FloatFormat::ScientificUpp{ sign: false, width: Some(width), precision: Some(precision)} => 
        format!("{:width$.prec$E}", &v, width = *width as usize, prec = *precision as usize),
      FloatFormat::ScientificUpp{ sign: true, width: None, precision: None} => 
        format!("{:+E}", &v),
      FloatFormat::ScientificUpp{ sign: true, width: Some(width), precision: None} => 
        format!("{:+width$E}", &v, width = *width as usize),
      FloatFormat::ScientificUpp{ sign: true, width: None, precision: Some(precision)} => 
        format!("{:+.prec$E}", &v, prec = *precision as usize),
      FloatFormat::ScientificUpp{ sign: true, width: Some(width), precision: Some(precision)} => 
        format!("{:+width$.prec$E}", &v, width = *width as usize, prec = *precision as usize),
      
      FloatFormat::ScientificLow{ sign: false, width: None, precision: None} =>
        format!("{:e}", &v),
      FloatFormat::ScientificLow{ sign: false, width: Some(width), precision: None} =>
        format!("{:width$e}", &v, width = *width as usize),
      FloatFormat::ScientificLow{ sign: false, width: None, precision: Some(precision)} =>
        format!("{:.prec$e}", &v, prec = *precision as usize),
      FloatFormat::ScientificLow{ sign: false, width: Some(width), precision: Some(precision)} =>
        format!("{:width$.prec$e}", &v, width = *width as usize, prec = *precision as usize),
      FloatFormat::ScientificLow{ sign: true, width: None, precision: None} =>
        format!("{:+e}", &v),
      FloatFormat::ScientificLow{ sign: true, width: Some(width), precision: None} =>
        format!("{:+width$e}", &v, width = *width as usize),
      FloatFormat::ScientificLow{ sign: true, width: None, precision: Some(precision)} =>
        format!("{:+.prec$e}", &v, prec = *precision as usize),
      FloatFormat::ScientificLow{ sign: true, width: Some(width), precision: Some(precision)} =>
        format!("{:+width$.prec$e}", &v, width = *width as usize, prec = *precision as usize),

      FloatFormat::EngineerLow{ sign, width: None, precision: None} =>
        libc_fmt!(format!("%{}g", if *sign { "+" } else { "" }), v),
      FloatFormat::EngineerLow{ sign, width: Some(width), precision: None} =>
        libc_fmt!(format!("%{}{}g", if *sign { "+" } else { "" }, width), v),
      FloatFormat::EngineerLow{ sign, width: None, precision: Some(prec)} =>
        libc_fmt!(format!("%{}.{}g", if *sign { "+" } else { "" }, prec), v),
      FloatFormat::EngineerLow{ sign, width: Some(width), precision: Some(prec)} =>
        libc_fmt!(format!("%{}{}.{}g", if *sign { "+" } else { "" }, width, prec), v),

      FloatFormat::EngineerUpp{ sign, width: None, precision: None} =>
        libc_fmt!(format!("%{}G", if *sign { "+" } else { "" }), v),
      FloatFormat::EngineerUpp{ sign, width: Some(width), precision: None} =>
        libc_fmt!(format!("%{}{}G", if *sign { "+" } else { "" }, width), v),
      FloatFormat::EngineerUpp{ sign, width: None, precision: Some(prec)} =>
        libc_fmt!(format!("%{}.{}G", if *sign { "+" } else { "" }, prec), v),
      FloatFormat::EngineerUpp{ sign, width: Some(width), precision: Some(prec)} =>
        libc_fmt!(format!("%{}{}.{}G", if *sign { "+" } else { "" }, width, prec), v),
    }
  }
}


#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_parse_float_fmt() {
    // Test decimal '%f'
    assert_eq!(
      FloatFormat::parse("%f").unwrap(),
      FloatFormat::Decimal { sign: false, zpad: false, width:None, precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%+f").unwrap(),
      FloatFormat::Decimal { sign: true, zpad: false, width:None, precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%04f").unwrap(),
      FloatFormat::Decimal { sign: false, zpad: true, width: Some(4), precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%+04f").unwrap(),
      FloatFormat::Decimal { sign: true, zpad: true, width: Some(4), precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%+04.2f").unwrap(),
      FloatFormat::Decimal { sign: true, zpad: true, width: Some(4), precision: Some(2) }
    );
    assert_eq!(
      FloatFormat::parse("%.10f").unwrap(),
      FloatFormat::Decimal { sign: false, zpad: false, width: None, precision: Some(10) }
    );
    assert_eq!(
      FloatFormat::parse("%10.11f").unwrap(),
      FloatFormat::Decimal { sign: false, zpad: false, width: Some(10), precision: Some(11) }
    );
    assert_eq!(
      FloatFormat::parse("%+10.6f").unwrap(),
      FloatFormat::Decimal { sign: true, zpad: false, width: Some(10), precision: Some(6) }
    );
    // Test scientific '%e'
    assert_eq!(
      FloatFormat::parse("%e").unwrap(),
      FloatFormat::ScientificLow { sign: false, width:None, precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%+e").unwrap(),
      FloatFormat::ScientificLow { sign: true, width:None, precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%.10e").unwrap(),
      FloatFormat::ScientificLow { sign: false, width: None, precision: Some(10) }
    );
    assert_eq!(
      FloatFormat::parse("%10.11e").unwrap(),
      FloatFormat::ScientificLow { sign: false, width: Some(10), precision: Some(11) }
    );
    assert_eq!(
      FloatFormat::parse("%+10.6e").unwrap(),
      FloatFormat::ScientificLow { sign: true, width: Some(10), precision: Some(6) }
    );
    /*
    // Test engineer '%g'
    assert_eq!(
      FloatFormat::parse("%g").unwrap(),
      FloatFormat::EngineerLow { sign: false, width:None, precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%+g").unwrap(),
      FloatFormat::EngineerLow { sign: true, width:None, precision: None }
    );
    assert_eq!(
      FloatFormat::parse("%.10g").unwrap(),
      FloatFormat::EngineerLow { sign: false, width: None, precision: Some(10) }
    );
    assert_eq!(
      FloatFormat::parse("%10.11g").unwrap(),
      FloatFormat::EngineerLow { sign: false, width: Some(10), precision: Some(11) }
    );
    assert_eq!(
      FloatFormat::parse("%+10.6g").unwrap(),
      FloatFormat::EngineerLow { sign: true, width: Some(10), precision: Some(6) }
    );*/
  }

  #[test]
  fn test_format_float() {
    // Decimal
    assert_eq!(FloatFormat::parse("%f").unwrap().format(1234.56789), String::from("1234.56789"));
    assert_eq!(FloatFormat::parse("%+f").unwrap().format(1234.56789), String::from("+1234.56789"));
    assert_eq!(FloatFormat::parse("%12f").unwrap().format(1234.56789), String::from("  1234.56789"));
    assert_eq!(FloatFormat::parse("%+12f").unwrap().format(1234.56789), String::from(" +1234.56789"));
    assert_eq!(FloatFormat::parse("%012f").unwrap().format(1234.56789), String::from("001234.56789"));
    assert_eq!(FloatFormat::parse("%+012f").unwrap().format(1234.56789), String::from("+01234.56789"));
    assert_eq!(FloatFormat::parse("%.2f").unwrap().format(1234.56789), String::from("1234.57"));
    assert_eq!(FloatFormat::parse("%+.2f").unwrap().format(1234.56789), String::from("+1234.57"));
    assert_eq!(FloatFormat::parse("%10.3f").unwrap().format(1234.56789), String::from("  1234.568"));
    assert_eq!(FloatFormat::parse("%+10.3f").unwrap().format(1234.56789), String::from(" +1234.568"));
    assert_eq!(FloatFormat::parse("%010.3f").unwrap().format(1234.56789), String::from("001234.568"));
    assert_eq!(FloatFormat::parse("%+010.3f").unwrap().format(1234.56789), String::from("+01234.568"));

    println!("{:?}", FloatFormat::parse("%.2e").unwrap());

    // Scientific Low
    assert_eq!(FloatFormat::parse("%e").unwrap().format(1234.56789), String::from("1.23456789e3"));
    assert_eq!(FloatFormat::parse("%+e").unwrap().format(1234.56789), String::from("+1.23456789e3"));
    assert_eq!(FloatFormat::parse("%15e").unwrap().format(1234.56789), String::from("   1.23456789e3"));
    assert_eq!(FloatFormat::parse("%+15e").unwrap().format(1234.56789), String::from("  +1.23456789e3"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(FloatFormat::parse("%.2e").unwrap().format(1234.56789), String::from("1.23e3"));
    assert_eq!(FloatFormat::parse("%+.2e").unwrap().format(1234.56789), String::from("+1.23e3"));
    assert_eq!(FloatFormat::parse("%10.3e").unwrap().format(1234.56789), String::from("   1.235e3"));
    assert_eq!(FloatFormat::parse("%+10.3e").unwrap().format(1234.56789), String::from("  +1.235e3"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));

    // Scientific Upp
    assert_eq!(FloatFormat::parse("%E").unwrap().format(1234.56789), String::from("1.23456789E3"));
    assert_eq!(FloatFormat::parse("%+E").unwrap().format(1234.56789), String::from("+1.23456789E3"));
    assert_eq!(FloatFormat::parse("%15E").unwrap().format(1234.56789), String::from("   1.23456789E3"));
    assert_eq!(FloatFormat::parse("%+15E").unwrap().format(1234.56789), String::from("  +1.23456789E3"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(FloatFormat::parse("%.2E").unwrap().format(1234.56789), String::from("1.23E3"));
    assert_eq!(FloatFormat::parse("%+.2E").unwrap().format(1234.56789), String::from("+1.23E3"));
    assert_eq!(FloatFormat::parse("%10.3E").unwrap().format(1234.56789), String::from("   1.235E3"));
    assert_eq!(FloatFormat::parse("%+10.3E").unwrap().format(1234.56789), String::from("  +1.235E3"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));


    // Engineer Low
    assert_eq!(FloatFormat::parse("%g").unwrap().format(1234.56789), String::from("1234.57"));
    assert_eq!(FloatFormat::parse("%+g").unwrap().format(1234.56789), String::from("+1234.57"));
    assert_eq!(FloatFormat::parse("%15g").unwrap().format(1234.56789), String::from("        1234.57"));
    assert_eq!(FloatFormat::parse("%+15g").unwrap().format(1234.56789), String::from("       +1234.57"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(FloatFormat::parse("%.2g").unwrap().format(1234.56789), String::from("1.2e+03"));
    assert_eq!(FloatFormat::parse("%+.2g").unwrap().format(1234.56789), String::from("+1.2e+03"));
    assert_eq!(FloatFormat::parse("%10.3g").unwrap().format(1234.56789), String::from("  1.23e+03"));
    assert_eq!(FloatFormat::parse("%+10.3g").unwrap().format(1234.56789), String::from(" +1.23e+03"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));

    // Engineer Upp
    assert_eq!(FloatFormat::parse("%G").unwrap().format(1234.56789), String::from("1234.57"));
    assert_eq!(FloatFormat::parse("%+G").unwrap().format(1234.56789), String::from("+1234.57"));
    assert_eq!(FloatFormat::parse("%15G").unwrap().format(1234.56789), String::from("        1234.57"));
    assert_eq!(FloatFormat::parse("%+15G").unwrap().format(1234.56789), String::from("       +1234.57"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(FloatFormat::parse("%.2G").unwrap().format(1234.56789), String::from("1.2E+03"));
    assert_eq!(FloatFormat::parse("%+.2G").unwrap().format(1234.56789), String::from("+1.2E+03"));
    assert_eq!(FloatFormat::parse("%10.3G").unwrap().format(1234.56789), String::from("  1.23E+03"));
    assert_eq!(FloatFormat::parse("%+10.3G").unwrap().format(1234.56789), String::from(" +1.23E+03"));
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));

  }

}
