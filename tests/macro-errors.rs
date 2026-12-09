#[test]
#[cfg(run_ui_tests)]
fn ui() -> Result<(), trybuild::TryBuildError> {
    let mut t = trybuild::TestCases::new();
    t.compile_fail("tests/ui/*.rs");
    t.run()
}
