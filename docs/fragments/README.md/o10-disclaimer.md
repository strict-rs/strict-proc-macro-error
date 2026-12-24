## Disclaimer
Please note that **this crate is not intended to be used in any way other
than error reporting in procedural macros**, use `Result` and `?` (possibly along with one of the
many helpers out there) for anything else.

<br>

#### License

<sup>
Licensed under either of <a href="LICENSE-APACHE">Apache License, Version
2.0</a> or <a href="LICENSE-MIT">MIT license</a> at your option.
</sup>

<br>

<sub>
Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in this crate by you, as defined in the Apache-2.0 license, shall
be dual licensed as above, without any additional terms or conditions.
</sub>


[compl_err]: https://doc.rust-lang.org/std/macro.compile_error.html
[`proc_macro::Diagnostic`]: https://doc.rust-lang.org/proc_macro/struct.Diagnostic.html

[crate::dummy]: https://github.com/strict-rs/strict-proc-macro-error/blob/upgrade/src/dummy.rs
[`abort_call_site!`]: https://github.com/strict-rs/strict-proc-macro-error/blob/upgrade/src/macros.rs
[`abort!`]: https://github.com/strict-rs/strict-proc-macro-error/blob/upgrade/src/macros.rs
[guide]: https://github.com/strict-rs/strict-proc-macro-error/blob/upgrade/src/lib.rs
