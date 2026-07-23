# Udon Compiler

A rough LLVM-IR to Udon bytecode compiler. Very WIP.

Codebase also needs a major cleanup

Notes:

- Unsigned ints in c++ are broken.

Basic Todo:

- [X] Basic primitive types
  - [ ] Arrays
- [X] Iteration / Jumps
- [X] Function calling
  - [ ] Recursion (oh god)
- [X] Integer comparison
- [ ] Float comparison (Some is implemented)
- [X] Integer Maths
  - [X] Add
  - [X] Sub
  - [X] Mul
  - [X] Div
  - [X] Rem
- [X] Float Maths
  - [X] Add
  - [X] Sub
  - [X] Mul
  - [X] Div
  - [X] Rem
- [ ] Bitwise
  - [ ] Left / Right Shifts
  - [ ] And
  - [ ] Or
  - [ ] Xor