# udon-rs

This repo contains a few WIP udon experiments in rust

- [crates/deserialiser](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/deserialiser): A rough port of OdinSerialiser to rust used to decode serialized udonprogram objects.
- [crates/udon](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/udon): Helper / Utility structs for other crates.
- [crates/udon-compiler](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/udon-compiler): A rough LLVM-IR to Udon bytecode compiler.
- [crates/udon-symbols](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/udon-symbols): Contains the `Value` enum + definitions for external Udon calls.
- [crates/udon-vm](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/udon-vm): A port of the Udon VM into rust.
- [crates/udon-explainer](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/udon-explainer): A UI tool that allows you to step through generated Udon Assembly.
- [crates/uasm](https://git.phazed.xyz/phaz/udon-rs/src/branch/main/crates/uasm): A small utility to read and write UASM code.