## Motivation

An invalid token and an invalid declaration need different spans. [`abort!`] can underline a sequence of tokens, while [`abort_call_site!`] points at the invocation. Converting a combined `syn::Error` preserves the first message and its range, then attaches each subsequent message to its own range.

The collector renders [`compile_error!`][compl_err] on stable and supports [`proc_macro::Diagnostic`][] with the nightly feature. Keeping the collector local to one expansion also lets a test inspect `Diagnostics::finish` without running a compiler plugin. See the [macro guide][guide] for the complete syntax.
