use std::fmt::{Display, LowerExp, UpperExp};
use std::num::ParseFloatError;
use std::str::FromStr;

// #[cfg(not(target_arch = "wasm32" ))]
#[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
use libc::{c_char, size_t};

use super::{parse_width_and_prec, ParseError};

pub trait Float:
  Copy + Display + LowerExp + UpperExp + PartialEq + PartialOrd + FromStr<Err = ParseFloatError>
{
  const PREC_MAX: usize;
  fn from_usize(v: usize) -> Self;
  fn lt0(self) -> bool;
  fn eq0(self) -> bool;
  fn abs(self) -> Self;
  fn log10(self) -> Self;
  fn is_he_minus3(self) -> bool;
  fn trunc_isize(self) -> isize;
}

impl Float for f32 {
  const PREC_MAX: usize = 8;
  fn from_usize(v: usize) -> Self {
    v as Self
  }
  fn lt0(self) -> bool {
    self < 0.
  }
  fn eq0(self) -> bool {
    self == 0.
  }
  fn abs(self) -> Self {
    f32::abs(self)
  }
  fn log10(self) -> Self {
    f32::log10(self)
  }
  fn is_he_minus3(self) -> bool {
    self >= -3.
  }
  fn trunc_isize(self) -> isize {
    f32::trunc(self) as isize
  }
}
impl Float for f64 {
  const PREC_MAX: usize = 17;
  fn from_usize(v: usize) -> Self {
    v as Self
  }
  fn lt0(self) -> bool {
    self < 0.
  }
  fn eq0(self) -> bool {
    self == 0.
  }
  fn abs(self) -> Self {
    f64::abs(self)
  }
  fn log10(self) -> Self {
    f64::log10(self)
  }
  fn is_he_minus3(self) -> bool {
    self >= -3.
  }
  fn trunc_isize(self) -> isize {
    f64::trunc(self) as isize
  }
}

#[derive(Eq, PartialEq, Debug)]
pub enum FloatFormat {
  Decimal {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    sign: bool,
    /// Flag telling if '0' instead of paces must be prepended to the ASCII serialization.
    zpad: bool,
    width: Option<u8>,
    precision: Option<u8>,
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
      FloatFormat::Decimal {
        sign,
        zpad,
        width,
        precision: None,
      } => {
        format!(
          "%{}{}{}f",
          if *sign { "+" } else { "" },
          if *zpad { "0" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
        )
      }
      FloatFormat::Decimal {
        sign,
        zpad,
        width,
        precision: Some(prec),
      } => {
        format!(
          "%{}{}{}.{}f",
          if *sign { "+" } else { "" },
          if *zpad { "0" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
          prec
        )
      }
      FloatFormat::ScientificLow {
        sign,
        width,
        precision: None,
      } => {
        format!(
          "%{}{}e",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
        )
      }
      FloatFormat::ScientificLow {
        sign,
        width,
        precision: Some(prec),
      } => {
        format!(
          "%{}{}.{}e",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
          prec
        )
      }
      FloatFormat::ScientificUpp {
        sign,
        width,
        precision: None,
      } => {
        format!(
          "%{}{}E",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
        )
      }
      FloatFormat::ScientificUpp {
        sign,
        width,
        precision: Some(prec),
      } => {
        format!(
          "%{}{}.{}E",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
          prec
        )
      }
      FloatFormat::EngineerLow {
        sign,
        width,
        precision: None,
      } => {
        format!(
          "%{}{}g",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
        )
      }
      FloatFormat::EngineerLow {
        sign,
        width,
        precision: Some(prec),
      } => {
        format!(
          "%{}{}.{}g",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
          prec
        )
      }
      FloatFormat::EngineerUpp {
        sign,
        width,
        precision: None,
      } => {
        format!(
          "%{}{}G",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
        )
      }
      FloatFormat::EngineerUpp {
        sign,
        width,
        precision: Some(prec),
      } => {
        format!(
          "%{}{}.{}G",
          if *sign { "+" } else { "" },
          if let Some(width) = width {
            width.to_string()
          } else {
            String::from("")
          },
          prec
        )
      }
    }
  }
}

// Size max of a formatted string.
// Max significant digit for f64 = 16-18, + exponent (5 chars max) + sign = 24
// Thus 50 should be more than enough
// #[cfg(not(target_arch = "wasm32" ))]
#[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
const OUT_STR_MAX_SIZE: size_t = 50;

// For the engineer notation, see https://github.com/rust-lang/rfcs/issues/844
// This macro is inspired by the code from https://crates.io/crates/gpoint
// #[cfg(not(target_arch = "wasm32" ))]
#[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
macro_rules! libc_fmt {
  ($fmt_str:expr, $val:expr) => {{
    let out_str = [0u8; OUT_STR_MAX_SIZE];
    let mut fmt_str = $fmt_str.as_bytes().to_vec();
    fmt_str.push(0); // very important to end with char '\0' !
    let n_chars = unsafe {
      libc::snprintf(
        out_str.as_ptr() as *mut c_char,
        OUT_STR_MAX_SIZE,
        fmt_str.as_ptr() as *const c_char,
        $val,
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
        Ok(FloatFormat::Decimal {
          sign: true,
          zpad: true,
          width,
          precision,
        })
      }
      [b'%', b'+', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::Decimal {
          sign: true,
          zpad: false,
          width,
          precision,
        })
      }
      [b'%', b'0', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::Decimal {
          sign: false,
          zpad: true,
          width,
          precision,
        })
      }
      [b'%', .., b'f'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::Decimal {
          sign: false,
          zpad: false,
          width,
          precision,
        })
      }
      // Scientific Low
      [b'%', b'+', .., b'e'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::ScientificLow {
          sign: true,
          width,
          precision,
        })
      }
      [b'%', .., b'e'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::ScientificLow {
          sign: false,
          width,
          precision,
        })
      }
      // Scientific Upper
      [b'%', b'+', .., b'E'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::ScientificUpp {
          sign: true,
          width,
          precision,
        })
      }
      [b'%', .., b'E'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::ScientificUpp {
          sign: false,
          width,
          precision,
        })
      }
      // Engineer Low
      [b'%', b'+', .., b'g'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::EngineerLow {
          sign: true,
          width,
          precision,
        })
      }
      [b'%', .., b'g'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::EngineerLow {
          sign: false,
          width,
          precision,
        })
      }
      // Engineer upp
      [b'%', b'+', .., b'G'] => {
        let (width, precision) = parse_width_and_prec(&s[2..s.len() - 1])?;
        Ok(FloatFormat::EngineerUpp {
          sign: true,
          width,
          precision,
        })
      }
      [b'%', .., b'G'] => {
        let (width, precision) = parse_width_and_prec(&s[1..s.len() - 1])?;
        Ok(FloatFormat::EngineerUpp {
          sign: false,
          width,
          precision,
        })
      }
      _ => Err(ParseError::ParseFmtError(format!(
        "Format '{}' must start with '%' and end with one of [feEgG].",
        s
      ))),
    }
  }

  pub fn format<F: Float>(&self, v: F) -> String
// where
    //   GPoint<F>: std::fmt::Display
  {
    match &self {
      FloatFormat::Decimal {
        sign: false,
        zpad: _,
        width: None,
        precision: None,
      } => format!("{}", &v),
      FloatFormat::Decimal {
        sign: true,
        zpad: _,
        width: None,
        precision: None,
      } => format!("{:+}", &v),
      FloatFormat::Decimal {
        sign: false,
        zpad: _,
        width: None,
        precision: Some(precision),
      } => format!("{:.prec$}", &v, prec = *precision as usize),
      FloatFormat::Decimal {
        sign: true,
        zpad: _,
        width: None,
        precision: Some(precision),
      } => format!("{:+.prec$}", &v, prec = *precision as usize),
      FloatFormat::Decimal {
        sign: false,
        zpad: false,
        width: Some(width),
        precision: None,
      } => format!("{:width$}", &v, width = *width as usize),
      FloatFormat::Decimal {
        sign: true,
        zpad: false,
        width: Some(width),
        precision: None,
      } => format!("{:+width$}", &v, width = *width as usize),
      FloatFormat::Decimal {
        sign: false,
        zpad: true,
        width: Some(width),
        precision: None,
      } => format!("{:0width$}", &v, width = *width as usize),
      FloatFormat::Decimal {
        sign: true,
        zpad: true,
        width: Some(width),
        precision: None,
      } => format!("{:+0width$}", &v, width = *width as usize),
      FloatFormat::Decimal {
        sign: false,
        zpad: false,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:width$.prec$}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),
      FloatFormat::Decimal {
        sign: true,
        zpad: false,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:+width$.prec$}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),
      FloatFormat::Decimal {
        sign: false,
        zpad: true,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:0width$.prec$}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),
      FloatFormat::Decimal {
        sign: true,
        zpad: true,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:+0width$.prec$}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),

      FloatFormat::ScientificUpp {
        sign: false,
        width: None,
        precision: None,
      } => format!("{:E}", &v),
      FloatFormat::ScientificUpp {
        sign: false,
        width: Some(width),
        precision: None,
      } => format!("{:width$E}", &v, width = *width as usize),
      FloatFormat::ScientificUpp {
        sign: false,
        width: None,
        precision: Some(precision),
      } => format!("{:.prec$E}", &v, prec = *precision as usize),
      FloatFormat::ScientificUpp {
        sign: false,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:width$.prec$E}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),
      FloatFormat::ScientificUpp {
        sign: true,
        width: None,
        precision: None,
      } => format!("{:+E}", &v),
      FloatFormat::ScientificUpp {
        sign: true,
        width: Some(width),
        precision: None,
      } => format!("{:+width$E}", &v, width = *width as usize),
      FloatFormat::ScientificUpp {
        sign: true,
        width: None,
        precision: Some(precision),
      } => format!("{:+.prec$E}", &v, prec = *precision as usize),
      FloatFormat::ScientificUpp {
        sign: true,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:+width$.prec$E}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),

      FloatFormat::ScientificLow {
        sign: false,
        width: None,
        precision: None,
      } => format!("{:e}", &v),
      FloatFormat::ScientificLow {
        sign: false,
        width: Some(width),
        precision: None,
      } => format!("{:width$e}", &v, width = *width as usize),
      FloatFormat::ScientificLow {
        sign: false,
        width: None,
        precision: Some(precision),
      } => format!("{:.prec$e}", &v, prec = *precision as usize),
      FloatFormat::ScientificLow {
        sign: false,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:width$.prec$e}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),
      FloatFormat::ScientificLow {
        sign: true,
        width: None,
        precision: None,
      } => format!("{:+e}", &v),
      FloatFormat::ScientificLow {
        sign: true,
        width: Some(width),
        precision: None,
      } => format!("{:+width$e}", &v, width = *width as usize),
      FloatFormat::ScientificLow {
        sign: true,
        width: None,
        precision: Some(precision),
      } => format!("{:+.prec$e}", &v, prec = *precision as usize),
      FloatFormat::ScientificLow {
        sign: true,
        width: Some(width),
        precision: Some(precision),
      } => format!(
        "{:+width$.prec$e}",
        &v,
        width = *width as usize,
        prec = *precision as usize
      ),

      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerLow {
        sign,
        width: None,
        precision: None,
      } => libc_fmt!(format!("%{}g", if *sign { "+" } else { "" }), v),
      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerLow {
        sign,
        width: Some(width),
        precision: None,
      } => libc_fmt!(format!("%{}{}g", if *sign { "+" } else { "" }, width), v),
      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerLow {
        sign,
        width: None,
        precision: Some(prec),
      } => libc_fmt!(format!("%{}.{}g", if *sign { "+" } else { "" }, prec), v),
      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerLow {
        sign,
        width: Some(width),
        precision: Some(prec),
      } => libc_fmt!(
        format!("%{}{}.{}g", if *sign { "+" } else { "" }, width, prec),
        v
      ),

      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerUpp {
        sign,
        width: None,
        precision: None,
      } => libc_fmt!(format!("%{}G", if *sign { "+" } else { "" }), v),
      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerUpp {
        sign,
        width: Some(width),
        precision: None,
      } => libc_fmt!(format!("%{}{}G", if *sign { "+" } else { "" }, width), v),
      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerUpp {
        sign,
        width: None,
        precision: Some(prec),
      } => libc_fmt!(format!("%{}.{}G", if *sign { "+" } else { "" }, prec), v),
      //#[cfg(not(target_arch = "wasm32" ))]
      #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
      FloatFormat::EngineerUpp {
        sign,
        width: Some(width),
        precision: Some(prec),
      } => libc_fmt!(
        format!("%{}{}.{}G", if *sign { "+" } else { "" }, width, prec),
        v
      ),

      // #[cfg(target_arch = "wasm32" )]
      #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
      FloatFormat::EngineerLow {
        sign,
        width,
        precision: None,
      } => write_engineering_low(v, F::PREC_MAX, width, *sign),
      // #[cfg(target_arch = "wasm32" )]
      #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
      FloatFormat::EngineerLow {
        sign,
        width,
        precision: Some(prec),
      } => write_engineering_low(v, *prec as usize, width, *sign),

      // #[cfg(target_arch = "wasm32" )]
      #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
      FloatFormat::EngineerUpp {
        sign,
        width,
        precision: None,
      } => write_engineering_upp(v, F::PREC_MAX, width, *sign),
      // #[cfg(target_arch = "wasm32" )]
      #[cfg(any(target_os = "windows", target_arch = "wasm32"))]
      FloatFormat::EngineerUpp {
        sign,
        width,
        precision: Some(prec),
      } => write_engineering_upp(v, *prec as usize, width, *sign),
    }
  }
}

// Taken from HadrienG here: https://github.com/HadrienG2/3photons-rust/blob/master/src/output.rs#L19
// with modification (to work with both f32 and f64)
// pub fn write_engineering(writer: &mut impl Write, x: f64, precision: usize) -> Result<(), Error> {
// #[cfg(target_arch = "wasm32" )]
#[cfg(any(target_os = "windows", target_arch = "wasm32"))]
pub fn write_engineering_low<F: Float>(
  x: F,
  precision: usize,
  width: &Option<u8>,
  sign: bool,
) -> String {
  let mut precision = precision;
  let sig_digits = precision + 1;
  let log_x = x.abs().log10();
  if (log_x.is_he_minus3() && log_x <= F::from_usize(sig_digits)) || x.eq0() {
    // Print using naive notation
    if !x.eq0() {
      // Since Rust's precision controls number of digits after the
      // decimal point, we must adjust it depending on magnitude in order
      // to operate at a constant number of significant digits.
      precision = (precision as isize - log_x.trunc_isize()) as usize;
      // Numbers smaller than 1 must get one extra digit since the leading
      // zero does not count as a significant digit.
      if log_x.lt0() {
        precision += 1
      }
    }
    if let Some(width) = width {
      format!(
        "{}{:width$.precision$}",
        if sign { "+" } else { "" },
        x,
        width = *width as usize,
        precision = precision
      )
    } else {
      format!(
        "{}{:.precision$}",
        if sign { "+" } else { "" },
        x,
        precision = precision
      )
    }
  } else {
    if let Some(width) = width {
      format!(
        "{}{:width$.precision$e}",
        if sign { "+" } else { "" },
        x,
        width = *width as usize,
        precision = precision
      )
    } else {
      format!(
        "{}{:.precision$e}",
        if sign { "+" } else { "" },
        x,
        precision = precision
      )
    }
  }
}

// #[cfg(target_arch = "wasm32" )]
#[cfg(any(target_os = "windows", target_arch = "wasm32"))]
pub fn write_engineering_upp<F: Float>(
  x: F,
  precision: usize,
  width: &Option<u8>,
  sign: bool,
) -> String {
  let mut precision = precision;
  let sig_digits = precision + 1;
  let log_x = x.abs().log10();
  if (log_x.is_he_minus3() && log_x <= F::from_usize(sig_digits)) || x.eq0() {
    // Print using naive notation
    if !x.eq0() {
      // Since Rust's precision controls number of digits after the
      // decimal point, we must adjust it depending on magnitude in order
      // to operate at a constant number of significant digits.
      precision = (precision as isize - log_x.trunc_isize()) as usize;
      // Numbers smaller than 1 must get one extra digit since the leading
      // zero does not count as a significant digit.
      if log_x.lt0() {
        precision += 1
      }
    }
    if let Some(width) = width {
      format!(
        "{}{:width$.precision$}",
        if sign { "+" } else { "" },
        x,
        width = *width as usize,
        precision = precision
      )
    } else {
      format!(
        "{}{:.precision$}",
        if sign { "+" } else { "" },
        x,
        precision = precision
      )
    }
  } else {
    if let Some(width) = width {
      format!(
        "{}{:width$.precision$E}",
        if sign { "+" } else { "" },
        x,
        width = *width as usize,
        precision = precision
      )
    } else {
      format!(
        "{}{:.precision$E}",
        if sign { "+" } else { "" },
        x,
        precision = precision
      )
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
      FloatFormat::Decimal {
        sign: false,
        zpad: false,
        width: None,
        precision: None
      }
    );
    assert_eq!(
      FloatFormat::parse("%+f").unwrap(),
      FloatFormat::Decimal {
        sign: true,
        zpad: false,
        width: None,
        precision: None
      }
    );
    assert_eq!(
      FloatFormat::parse("%04f").unwrap(),
      FloatFormat::Decimal {
        sign: false,
        zpad: true,
        width: Some(4),
        precision: None
      }
    );
    assert_eq!(
      FloatFormat::parse("%+04f").unwrap(),
      FloatFormat::Decimal {
        sign: true,
        zpad: true,
        width: Some(4),
        precision: None
      }
    );
    assert_eq!(
      FloatFormat::parse("%+04.2f").unwrap(),
      FloatFormat::Decimal {
        sign: true,
        zpad: true,
        width: Some(4),
        precision: Some(2)
      }
    );
    assert_eq!(
      FloatFormat::parse("%.10f").unwrap(),
      FloatFormat::Decimal {
        sign: false,
        zpad: false,
        width: None,
        precision: Some(10)
      }
    );
    assert_eq!(
      FloatFormat::parse("%10.11f").unwrap(),
      FloatFormat::Decimal {
        sign: false,
        zpad: false,
        width: Some(10),
        precision: Some(11)
      }
    );
    assert_eq!(
      FloatFormat::parse("%+10.6f").unwrap(),
      FloatFormat::Decimal {
        sign: true,
        zpad: false,
        width: Some(10),
        precision: Some(6)
      }
    );
    // Test scientific '%e'
    assert_eq!(
      FloatFormat::parse("%e").unwrap(),
      FloatFormat::ScientificLow {
        sign: false,
        width: None,
        precision: None
      }
    );
    assert_eq!(
      FloatFormat::parse("%+e").unwrap(),
      FloatFormat::ScientificLow {
        sign: true,
        width: None,
        precision: None
      }
    );
    assert_eq!(
      FloatFormat::parse("%.10e").unwrap(),
      FloatFormat::ScientificLow {
        sign: false,
        width: None,
        precision: Some(10)
      }
    );
    assert_eq!(
      FloatFormat::parse("%10.11e").unwrap(),
      FloatFormat::ScientificLow {
        sign: false,
        width: Some(10),
        precision: Some(11)
      }
    );
    assert_eq!(
      FloatFormat::parse("%+10.6e").unwrap(),
      FloatFormat::ScientificLow {
        sign: true,
        width: Some(10),
        precision: Some(6)
      }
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
    assert_eq!(
      FloatFormat::parse("%f").unwrap().format(1234.56789),
      String::from("1234.56789")
    );
    assert_eq!(
      FloatFormat::parse("%+f").unwrap().format(1234.56789),
      String::from("+1234.56789")
    );
    assert_eq!(
      FloatFormat::parse("%12f").unwrap().format(1234.56789),
      String::from("  1234.56789")
    );
    assert_eq!(
      FloatFormat::parse("%+12f").unwrap().format(1234.56789),
      String::from(" +1234.56789")
    );
    assert_eq!(
      FloatFormat::parse("%012f").unwrap().format(1234.56789),
      String::from("001234.56789")
    );
    assert_eq!(
      FloatFormat::parse("%+012f").unwrap().format(1234.56789),
      String::from("+01234.56789")
    );
    assert_eq!(
      FloatFormat::parse("%.2f").unwrap().format(1234.56789),
      String::from("1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%+.2f").unwrap().format(1234.56789),
      String::from("+1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%10.3f").unwrap().format(1234.56789),
      String::from("  1234.568")
    );
    assert_eq!(
      FloatFormat::parse("%+10.3f").unwrap().format(1234.56789),
      String::from(" +1234.568")
    );
    assert_eq!(
      FloatFormat::parse("%010.3f").unwrap().format(1234.56789),
      String::from("001234.568")
    );
    assert_eq!(
      FloatFormat::parse("%+010.3f").unwrap().format(1234.56789),
      String::from("+01234.568")
    );

    println!("{:?}", FloatFormat::parse("%.2e").unwrap());

    // Scientific Low
    assert_eq!(
      FloatFormat::parse("%e").unwrap().format(1234.56789),
      String::from("1.23456789e3")
    );
    assert_eq!(
      FloatFormat::parse("%+e").unwrap().format(1234.56789),
      String::from("+1.23456789e3")
    );
    assert_eq!(
      FloatFormat::parse("%15e").unwrap().format(1234.56789),
      String::from("   1.23456789e3")
    );
    assert_eq!(
      FloatFormat::parse("%+15e").unwrap().format(1234.56789),
      String::from("  +1.23456789e3")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(
      FloatFormat::parse("%.2e").unwrap().format(1234.56789),
      String::from("1.23e3")
    );
    assert_eq!(
      FloatFormat::parse("%+.2e").unwrap().format(1234.56789),
      String::from("+1.23e3")
    );
    assert_eq!(
      FloatFormat::parse("%10.3e").unwrap().format(1234.56789),
      String::from("   1.235e3")
    );
    assert_eq!(
      FloatFormat::parse("%+10.3e").unwrap().format(1234.56789),
      String::from("  +1.235e3")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));

    // Scientific Upp
    assert_eq!(
      FloatFormat::parse("%E").unwrap().format(1234.56789),
      String::from("1.23456789E3")
    );
    assert_eq!(
      FloatFormat::parse("%+E").unwrap().format(1234.56789),
      String::from("+1.23456789E3")
    );
    assert_eq!(
      FloatFormat::parse("%15E").unwrap().format(1234.56789),
      String::from("   1.23456789E3")
    );
    assert_eq!(
      FloatFormat::parse("%+15E").unwrap().format(1234.56789),
      String::from("  +1.23456789E3")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(
      FloatFormat::parse("%.2E").unwrap().format(1234.56789),
      String::from("1.23E3")
    );
    assert_eq!(
      FloatFormat::parse("%+.2E").unwrap().format(1234.56789),
      String::from("+1.23E3")
    );
    assert_eq!(
      FloatFormat::parse("%10.3E").unwrap().format(1234.56789),
      String::from("   1.235E3")
    );
    assert_eq!(
      FloatFormat::parse("%+10.3E").unwrap().format(1234.56789),
      String::from("  +1.235E3")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));

    // Engineer Low
    assert_eq!(
      FloatFormat::parse("%g").unwrap().format(1234.56789),
      String::from("1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%+g").unwrap().format(1234.56789),
      String::from("+1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%15g").unwrap().format(1234.56789),
      String::from("        1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%+15g").unwrap().format(1234.56789),
      String::from("       +1234.57")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(
      FloatFormat::parse("%.2g").unwrap().format(1234.56789),
      String::from("1.2e+03")
    );
    assert_eq!(
      FloatFormat::parse("%+.2g").unwrap().format(1234.56789),
      String::from("+1.2e+03")
    );
    assert_eq!(
      FloatFormat::parse("%10.3g").unwrap().format(1234.56789),
      String::from("  1.23e+03")
    );
    assert_eq!(
      FloatFormat::parse("%+10.3g").unwrap().format(1234.56789),
      String::from(" +1.23e+03")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));

    // Engineer Upp
    assert_eq!(
      FloatFormat::parse("%G").unwrap().format(1234.56789),
      String::from("1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%+G").unwrap().format(1234.56789),
      String::from("+1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%15G").unwrap().format(1234.56789),
      String::from("        1234.57")
    );
    assert_eq!(
      FloatFormat::parse("%+15G").unwrap().format(1234.56789),
      String::from("       +1234.57")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%015e").unwrap().format(1234.56789), String::from("0001.23456789e3"));
    // assert_eq!(FloatFormat::parse("%+015e").unwrap().format(1234.56789), String::from("+001.23456789e3"));
    assert_eq!(
      FloatFormat::parse("%.2G").unwrap().format(1234.56789),
      String::from("1.2E+03")
    );
    assert_eq!(
      FloatFormat::parse("%+.2G").unwrap().format(1234.56789),
      String::from("+1.2E+03")
    );
    assert_eq!(
      FloatFormat::parse("%10.3G").unwrap().format(1234.56789),
      String::from("  1.23E+03")
    );
    assert_eq!(
      FloatFormat::parse("%+10.3G").unwrap().format(1234.56789),
      String::from(" +1.23E+03")
    );
    // Do not support 0 padding so far
    // assert_eq!(FloatFormat::parse("%010.3e").unwrap().format(1234.56789), String::from("0001.235e3"));
    // assert_eq!(FloatFormat::parse("%+010.3e").unwrap().format(1234.56789), String::from("+001.235e3"));
  }
}
