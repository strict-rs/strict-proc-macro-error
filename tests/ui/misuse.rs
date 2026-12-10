use strict_proc_macro_error::abort;
use strict_proc_macro_error::Abort;

struct Foo;

fn main() -> Result<(), Abort> {
    abort!(Foo, "BOOM")
}
