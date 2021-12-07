


pub enum FloatFormat {
  Decimal {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    /// Depending on the serialization, this information is taken into account (or not), if present.
    /// E.g, it is used to build a String in the case of a `composite String`!
    /// The default value is `false`.
    sign: bool,
    /// Flag telling if '0' instead of paces must be prepended to the ASCII serialization.
    /// Depending on the serialization, this information is taken into account (or not), if present.
    /// E.g, it is used to build a String in the case of a `Composite String`!
    /// The default value is `false`.
    zpad: bool,
    /// The width is important for aligned ASCII serialization, it is thus mandatory.
    /// In the case of a `Composite String`, a width = 0 means do not account for the width,
    /// else account for it.
    width: u8,
    /// The precision may be reduncdant wiht the decimal `Coder`.
    /// Again, depending on the serialization, this information may be taken into accout or not.
    precision: u8
  },
  Scientific { // sign depends on serializer
  /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
  /// Depending on the serialization, this information is taken into account (or not), if present.
  /// E.g, it is used to build a String in the case of a `composite String`!
  /// The default value is `false`.
  // Remark: here we do not use the zero-padding since the lenght (excluding the sign) must be the same
  sign: bool,
    /// The width is important for aligned ASCII serialization, it is thus mandatory.
    /// In the case of a `Composite String`, a width = 0 means do not account for the width,
    /// else account for it.
    width: u8,
    /// The precision may be reduncdant wiht the decimal `Coder`.
    /// Again, depending on the serialization, this information may be taken into accout or not.
    precision: u8,
  },
  /// The engineer notation is often used because is allow for a compact representation, while
  /// ensuring a easy reading of values which are not too small nor too large.
  Engineer {
    /// Flag telling if the sign '+' sign must be prepended to the ASCII serialization.
    /// Depending on the serialization, this information is taken into account (or not), if present.
    /// E.g, it is used to build a String in the case of a `composite String`!
    /// The default value is `false`.
    sign: bool, // the sign is useful to know if there are negative values (then the serializer decide to account or not of the sign)
    /// The width is important for aligned ASCII serialization, it is thus mandatory.
    /// In the case of a `Composite String`, a width = 0 means do not account for the width,
    /// else account for it.
    width: u8,
    /// The precision may be redundant with the decimal `Coder`.
    /// Again, depending on the serialization, this information may be taken into account or not.
    precision: u8,
  },
}

impl ToString for FloatFormat {
  fn to_string(&self) -> String {
    match &self {
      &FloatFormat::Decimal{ sign, zpad, width, precision} => {
        format!(
          "%{}{}{}.{}f",
          if *sign { "+" } else { "" },
          if *zpad { "0" } else { "" },
          *width,
          *precision
        )
      },
      &FloatFormat::Scientific{ sign, width, precision} => {
        format!(
          "%{}{}.{}e",
          if *sign { "+" } else { "" },
          *width,
          *precision
        )
      },
      &FloatFormat::Engineer{ sign, width, precision} => {
        format!(
          "%{}{}.{}g",
          if *sign { "+" } else { "" },
          *width,
          *precision
        )
      },
    }
  }
}

// parse
// format

