use test_crate::*;

emit!(one, two, three, four, five);
emit_notes!(one, two);
children_messages!(one, two, three, four);
abort_notes!(one, two);
to_tokens_span!(std::option::Option);
warned!(generated_despite_a_warning);

fn main() {
    generated_despite_a_warning();
}
