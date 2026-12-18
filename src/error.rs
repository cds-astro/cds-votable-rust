//! Definition of the VOTable errors.
// TODO: replace quick_error by anyhow and thiserror.

use std::{
  num::{ParseFloatError, ParseIntError},
  str::ParseBoolError,
};

use quick_error::quick_error;

quick_error! {
  #[derive(Debug)]
  pub enum VOTableError {
    UnexpectedAttr(attr: String, tag: &'static str) {
      display("Unexpected attribute {} in tag {}", attr, tag)
    }
    UnexpectedEmptyTag(tag: String, context_tag: &'static str) {
      display("Unexpected empty tag {} in tag {}", tag, context_tag)
    }
    UnexpectedStartTag(tag: String, context_tag: &'static str) {
      display("Unexpected start tag {} in tag {}", tag, context_tag)
    }
    UnexpectedEndTag(tag: String, context_tag: &'static str) {
      display("Unexpected end tag {} in tag {}", tag, context_tag)
    }
    WrongFieldNumber(expected: usize, actual: usize) {
      display("Wrong number of fields in row. Expected: {}. Actual: {}.", expected, actual)
    }
    Variant(err: String) {
      display("Error parsing variant: {}", err)
    }
    ParseBool(err: ParseBoolError) {
      display("Error parsing a boolean: {}", err)
    }
    ParseInt(err: ParseIntError) {
      display("Error parsing an integer: {}", err)
    }
    ParseFloat(err: ParseFloatError) {
      display("Error parsing a float: {}", err)
    }
    ParseYear(year: String, err: ParseFloatError) {
      display("Error parsing a Besselian or Julian year '{}': {}", year, err)
    }
    ParseDatatype(err: String) {
      display("Error parsing Datatype: {}", err)
    }
    Read(err: quick_xml::Error) {
      display("Error while reading: {}", err)
    }
    Write(err: std::io::Error) {
      display("Error while writing: {}", err)
    }
    Attr(err: quick_xml::events::attributes::AttrError) {
      display("Attributes error: {}", err)
    }
    PrematureEOF(tag: &'static str) {
      display("Premature End Of File encountered in tag {}", tag)
    }
    Io(err: std::io::Error) {
      display("I/O error: {}", err)
    }
    Utf8(err: std::str::Utf8Error) {
      display("Utf8 error, valid up to {}", err.valid_up_to())
    }
    FromUtf8(err: std::string::FromUtf8Error) {
      display("Utf8 error, valid up to {}", err)
    }
    FromUCS2(err: ucs2::Error) {
      display("From UCS2 error: {:?}", err)
    }
    ToUCS2(err: ucs2::Error) {
      display("To UCS2 error: {:?}", err)
    }
    Json(err: serde_json::Error) {
      display("Serde JSON error: {:?}", err)
    }
    Yaml(err: serde_yaml::Error) {
      display("Serde Yaml error: {:?}", err)
    }
    TomlSer(err: toml::ser::Error) {
      display("Serde Toml error: {:?}", err)
    }
    TomlDe(err: toml::de::Error) {
      display("Serde Toml error: {:?}", err)
    }
    Custom(err: std::string::String) {
      display("Custom error: {}", err)
    }
  }
}

impl serde::de::Error for VOTableError {
  fn custom<T: std::fmt::Display>(desc: T) -> Self {
    VOTableError::Custom(desc.to_string())
  }
}

impl serde::ser::Error for VOTableError {
  fn custom<T: std::fmt::Display>(desc: T) -> Self {
    VOTableError::Custom(desc.to_string())
  }
}

#[cfg(test)]
mod tests {
  use std::io::Cursor;

  use quick_xml::Reader;

  use super::VOTableError;
  use crate::{
    impls::mem::InMemTableDataRows,
    iter::{TableIter, elems::BinaryRowValueIterator},
    table::Table,
    votable::VOTableWrapper,
  };

  #[test]
  fn test_unexpected_start_tag() {
    let xml = r#"<VOTABLE version="1.4"><RESOURCE><FOO></FOO></RESOURCE></VOTABLE>"#;
    let err = VOTableWrapper::<InMemTableDataRows>::from_ivoa_xml_str(xml).unwrap_err();
    assert_eq!(err.to_string(), "Unexpected start tag FOO in tag RESOURCE");
    assert!(matches!(err, VOTableError::UnexpectedStartTag(tag, "RESOURCE") if tag == "FOO"));
  }

  /// Here the tag comes from raw bytes, not validated by the XML parser: the fixed-size buffer may
  /// contain invalid UTF-8 (e.g. a truncated multi-byte char), which must not panic.
  #[test]
  fn test_unexpected_end_tag_invalid_utf8() {
    let mut reader = Reader::from_reader(Cursor::new(b"</STREAM\xC3\xA9>".as_slice()));
    let mut table = Table::new();
    let err = BinaryRowValueIterator::new(&mut reader, &mut table, vec![])
      .read_to_end()
      .unwrap_err();
    assert!(
      matches!(err, VOTableError::UnexpectedEndTag(tag, "STREAM") if tag == "STREAM\u{FFFD}")
    );
  }
}
