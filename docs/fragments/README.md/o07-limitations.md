## Limitations

| Configuration | Errors | Warnings and help |
|---|---|---|
| Default, including on a nightly compiler | Emit `compile_error!` tokens. | Ignore warnings and use the parent diagnostic's span for help. |
| `nightly` feature on a nightly compiler | Report through `proc_macro::Diagnostic` during expansion. | Emit warnings and preserve separate help spans. |

Use `Diagnostics::set_dummy` to supply replacement tokens when an expansion fails. Use `append_dummy` to extend them. If a macro panics, the compiler reports the panic and the collector cannot finish.
