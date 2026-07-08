use bytes::{Buf, Bytes};
use enum_from::EnumTryFrom;

use crate::odin_str_ext::OdinStrExt;

#[derive(Debug, PartialEq, EnumTryFrom, Clone)]
#[repr(u8)]
pub enum EntryTypes{
  Invalid = 0x0,
  NamedStartOfReferenceNode = 0x1,
  UnnamedStartOfReferenceNode = 0x2,
  NamedStartOfStructNode = 0x3,
  UnnamedStartOfStructNode = 0x4,
  EndOfNode = 0x5,
  StartOfArray = 0x6,
  EndOfArray = 0x7,
  PrimitiveArray = 0x8,
  NamedInternalReference = 0x9,
  UnnamedInternalReference = 0xA,
  NamedExternalReferenceByIndex = 0xB,
  UnnamedExternalReferenceByIndex = 0xC,
  NamedExternalReferenceByGuid = 0xD,
  UnnamedExternalReferenceByGuid = 0xE,
  NamedSByte = 0xF,
  UnnamedSByte = 0x10,
  NamedByte = 0x11,
  UnnamedByte = 0x12,
  NamedShort = 0x13,
  UnnamedShort = 0x14,
  NamedUShort = 0x15,
  UnnamedUShort = 0x16,
  NamedInt = 0x17,
  UnnamedInt = 0x18,
  NamedUInt = 0x19,
  UnnamedUInt = 0x1A,
  NamedLong = 0x1B,
  UnnamedLong = 0x1C,
  NamedULong = 0x1D,
  UnnamedULong = 0x1E,
  NamedFloat = 0x1F,
  UnnamedFloat = 0x20,
  NamedDouble = 0x21,
  UnnamedDouble = 0x22,
  NamedDecimal = 0x23,
  UnnamedDecimal = 0x24,
  NamedChar = 0x25,
  UnnamedChar = 0x26,
  NamedString = 0x27,
  UnnamedString = 0x28,
  NamedGuid = 0x29,
  UnnamedGuid = 0x2A,
  NamedBoolean = 0x2B,
  UnnamedBoolean = 0x2C,
  NamedNull = 0x2D,
  UnnamedNull = 0x2E,
  TypeName = 0x2F,
  TypeID = 0x30,
  EndOfStream = 0x31,
  NamedExternalReferenceByString = 0x32,
  UnnamedExternalReferenceByString = 0x33
}

pub fn is_next_array( buf: &mut Bytes ) -> bool{
  let entry_byte = buf[0];

  entry_byte == EntryTypes::StartOfArray as u8 || 
  entry_byte == EntryTypes::PrimitiveArray as u8
}

pub fn peek_entry( buf: &mut Bytes ) -> ( Option<String>, EntryTypes ){
  let entry_byte = buf.get_u8();

  let entry_type = if buf.len() > 0{
    EntryTypes::try_from(entry_byte).unwrap_or(EntryTypes::Invalid)
  } else{
    EntryTypes::EndOfStream
  };

  let mut name: Option<String> = None;

  match entry_type{
    EntryTypes::EndOfStream => {},

    EntryTypes::NamedStartOfReferenceNode | 
    EntryTypes::NamedStartOfStructNode => name = Some(buf.get_odin_str()),
    
    EntryTypes::UnnamedStartOfReferenceNode |
    EntryTypes::UnnamedStartOfStructNode => {},

    EntryTypes::EndOfNode => {},

    EntryTypes::StartOfArray => {},
    EntryTypes::EndOfArray => {},

    EntryTypes::PrimitiveArray => {},

    EntryTypes::NamedInternalReference => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedInternalReference => {},

    EntryTypes::NamedExternalReferenceByIndex => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedExternalReferenceByIndex => {},

    EntryTypes::NamedExternalReferenceByGuid => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedExternalReferenceByGuid => {},

    EntryTypes::NamedExternalReferenceByString => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedExternalReferenceByString => {},

    EntryTypes::NamedSByte => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedSByte => {},

    EntryTypes::NamedByte => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedByte => {},

    EntryTypes::NamedShort => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedShort => {},

    EntryTypes::NamedUShort => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedUShort => {},

    EntryTypes::NamedInt => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedInt => {},

    EntryTypes::NamedUInt => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedUInt => {},

    EntryTypes::NamedLong => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedLong => {},

    EntryTypes::NamedULong => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedULong => {},

    EntryTypes::NamedFloat => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedFloat => {},

    EntryTypes::NamedDouble => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedDouble => {},

    EntryTypes::NamedDecimal => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedDecimal => {},

    EntryTypes::NamedChar => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedChar => {},

    EntryTypes::NamedString => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedString => {},

    EntryTypes::NamedGuid => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedGuid => {},

    EntryTypes::NamedBoolean => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedBoolean => {},

    EntryTypes::NamedNull => name = Some(buf.get_odin_str()),

    EntryTypes::UnnamedNull => {},

    EntryTypes::TypeName |
    EntryTypes::TypeID => panic!("Invalid binary data stream: BinaryEntryType.TypeName and BinaryEntryType.TypeID must never be peeked by the binary reader."),

    EntryTypes::Invalid => panic!("Invalid binary data stream: could not parse peeked BinaryEntryType byte. {} into a known entry type", entry_byte),
  }

  return ( name, entry_type );
}