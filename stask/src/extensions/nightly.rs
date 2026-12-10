//! Nightly-toolchain gate behind `just x nightly`.

use strict_standard::OutputPolicy;
use strict_standard::Workspace;
use template_core::cli::context::CommandContext;
use template_core::sys::process::ToolColor;
use template_core::sys::process::require_success;

/// Cargo invocations run in order on the nightly toolchain.
const STEPS: [&[&str]; 2] = [&["clippy", "--workspace", "--all-targets", "--all-features"], &[
  "test", "--workspace", "--all-features",
]];

/// Lint, then test, every workspace feature on the nightly toolchain.
///
/// # Errors
///
/// Returns the process failure of the first step that cannot run or exits unsuccessfully.
#[allow(
  clippy::single_call_fn,
  reason = "the gate owns its toolchain, step order and fail-fast rule separately from command dispatch"
)]
pub(super) fn run(context: &CommandContext<impl Workspace>) -> template_core::Result<()> {
  for step in STEPS {
    let arguments = step.iter().map(|argument| (*argument).to_owned()).collect::<Vec<_>>();
    let request = context.cargo_with_toolchain_request(
      "nightly",
      &arguments,
      ToolColor::CargoGlobal,
      OutputPolicy::Inherit,
      OutputPolicy::Inherit,
      &[],
    );
    drop(require_success(context.execute_process(&request)?)?);
  }
  Ok(())
}

#[cfg(test)]
mod tests {
  use std::ffi::OsString;
  use std::path::PathBuf;
  use std::sync::Arc;

  use strict_test_support::PredicateFailure;
  use strict_test_support::RecordingEffects;
  use strict_test_support::RecordingWorkspace;
  use strict_test_support::TestFailure;
  use strict_test_support::ensure_that;
  use strict_test_support::process_output;
  use template_core::cli::color::ColorContext;
  use template_core::cli::context::CommandContext;

  use crate::extensions::ProjectCommand;
  use crate::extensions::execute;

  /// Arguments of the lint step, as passed to `rustup`.
  const CLIPPY: &[&str] = &[
    "run", "nightly", "cargo", "--color", "auto", "clippy", "--workspace", "--all-targets", "--all-features",
  ];

  /// Arguments of the test step, as passed to `rustup`.
  const TEST: &[&str] = &[
    "run", "nightly", "cargo", "--color", "auto", "test", "--workspace", "--all-features",
  ];

  /// Gate result and every effect it requested.
  type Execution = (template_core::Result<()>, Arc<RecordingEffects>);

  /// The program and arguments of one requested process.
  type Invocation = (OsString, Vec<OsString>);

  /// Fixture setup failure or rejected gate observation.
  #[derive(Debug, thiserror::Error)]
  enum GateTestFailure {
    /// A process-output fixture could not be constructed.
    #[error(transparent)]
    Fixture(#[from] TestFailure),
    /// The gate result or its requests broke the contract.
    #[error(transparent)]
    Observation(#[from] Box<PredicateFailure<Execution>>),
  }

  /// Dispatches the `nightly` command against child processes that exit with `statuses` in call
  /// order.
  ///
  /// The gate must succeed exactly when `succeeds` is set, and it must request exactly `expected`
  /// from `rustup`, in order.
  fn ensure_gate(statuses: &[i32], succeeds: bool, expected: &[&[&str]], contract: &'static str) -> Result<(), GateTestFailure> {
    let effects = Arc::new(RecordingEffects::default());
    for status in statuses {
      effects.queue_process_result(Ok(process_output(*status, Vec::new(), Vec::new())?));
    }
    let (context, _output): (CommandContext<RecordingWorkspace>, _) = CommandContext::with_captured_effects(
      PathBuf::from("/repository"),
      ColorContext::captured_auto_for_tests(),
      Arc::clone(&effects),
    );
    let wanted: Vec<Invocation> = expected
      .iter()
      .map(|arguments| (OsString::from("rustup"), arguments.iter().map(OsString::from).collect()))
      .collect();
    let execution: Execution = (execute(ProjectCommand::Nightly, &context), effects);
    ensure_that(execution, contract, |observed| {
      let requested: Vec<Invocation> = observed
        .1
        .process_requests()
        .iter()
        .map(|request| (request.program.clone(), request.arguments.clone()))
        .collect();
      (observed.0.is_ok(), requested) == (succeeds, wanted)
    })
    .map(drop)
    .map_err(|source| Box::new(source).into())
  }

  #[test]
  fn lints_then_tests_every_feature_on_nightly() -> Result<(), GateTestFailure> {
    ensure_gate(
      &[0, 0],
      true,
      &[CLIPPY, TEST],
      "the gate must run Clippy and then the tests with every feature on nightly",
    )
  }

  #[test]
  fn stops_after_a_failed_lint() -> Result<(), GateTestFailure> {
    ensure_gate(&[101], false, &[CLIPPY], "a failed lint must fail the gate before any test runs")
  }
}
