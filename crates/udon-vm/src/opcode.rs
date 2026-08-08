use anyhow::bail;
use enum_from::EnumTryFrom;

#[derive(Debug, PartialEq, EnumTryFrom, Clone)]
#[repr(u32)]
pub enum OpCode{
  Nop = 0,

  /// Pushes the next value onto the stack
  Push = 1,

  /// Removes the next value from the stack
  Pop = 2,

  /// If the value in the heap at the address next in the stack is false, jump to the next address specified in the stack
  JumpIfFalse = 4,

  /// Jump to the next address in bytecode
  Jump = 5,

  /// The next address in the stack specifies the call (heap lookup), 
  Extern = 6,

  Annotation = 7,

  /// Jump to the value of the next (address in the stack) in the heap
  JumpIndirect = 8,

  /// Pop 2 values from the stack, overwrite the first value in the heap with the second value in the heap
  Copy = 9,
}

impl OpCode{
  pub fn as_asm_string( &self ) -> &str{
    match self{
      Self::Nop => "NOP",
      Self::Push => "PUSH",
      Self::Pop => "POP",
      Self::JumpIfFalse => "JUMP_IF_FALSE",
      Self::Jump => "JUMP",
      Self::Extern => "EXTERN",
      Self::Annotation => "ANNOTATION",
      Self::JumpIndirect => "JUMP_INDIRECT",
      Self::Copy => "COPY"
    }
  }

  pub fn from_asm_string( asm: &str ) -> anyhow::Result<Self>{
    Ok(match asm{
      "NOP" => Self::Nop,
      "PUSH" => Self::Push,
      "POP" => Self::Pop,
      "JUMP_IF_FALSE" => Self::JumpIfFalse,
      "JUMP" => Self::Jump,
      "EXTERN" => Self::Extern,
      "ANNOTATION" => Self::Annotation,
      "JUMP_INDIRECT" => Self::JumpIndirect,
      "COPY" => Self::Copy,
      _ => bail!("Invalid asm string")
    })
  }
}