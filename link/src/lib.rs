//! Stands in for the `windows-link` crate. The original makes import libraries with a tool that is not part of the Rust
//! toolchain for GNU. Here functions are only declared, and `build.rs` hands the linker the DLLs of this Windows.
#![no_std]

#[macro_export]
macro_rules! link {
    ($library:literal $abi:literal $($link_name:literal)? fn $($function:tt)*) => (
        extern $abi {
            $(#[link_name=$link_name])?
            pub fn $($function)*;
        }
    )
}
