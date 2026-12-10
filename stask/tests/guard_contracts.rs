//! Guard contracts of the built `stask` extension runner.

#[cfg(test)]
/// Exit-code and stream contracts of `stask x` as a direct caller and as `just x` runs it.
mod tests {
  use std::convert::Infallible;
  use std::path::Path;

  use strict_standard::EnvironmentChange;
  use strict_test_support::BinaryCaptureError;
  use strict_test_support::CapturedBinary;
  use strict_test_support::PredicateFailure;
  use strict_test_support::capture_binary_with;
  use strict_test_support::ensure_that;

  /// One captured `stask` run, or the failure to prepare or run it.
  type Run = Result<CapturedBinary, BinaryCaptureError<Infallible>>;

  /// Runs `stask` with `arguments` outside CI, with the `just` guard variable set or removed.
  fn extension_run(arguments: &[&str], guard: Option<&str>) -> Run {
    capture_binary_with(Path::new(env!("CARGO_BIN_EXE_stask")), arguments, |request| {
      request.environment.extend([
        EnvironmentChange::Remove {
          name: "CI".into()
        },
        guard.map_or_else(
          || EnvironmentChange::Remove {
            name: "STASK_VIA_JUST".into(),
          },
          |signal| EnvironmentChange::Set {
            name:  "STASK_VIA_JUST".into(),
            value: signal.into(),
          },
        ),
      ]);
      Ok(())
    })
  }

  /// Checks that a run printed nothing, exited one, and named `fragment` on standard error.
  fn ensure_refused(run: Run, fragment: &str, contract: &'static str) -> Result<(), Box<PredicateFailure<Run>>> {
    ensure_that(run, contract, |observed| {
      let refusal = observed.as_ref().ok().map(|captured| {
        (
          captured.output.status.code(),
          captured.output.stdout.is_empty(),
          String::from_utf8_lossy(&captured.output.stderr).contains(fragment),
        )
      });
      refusal == Some((Some(1), true, true))
    })
    .map(drop)
    .map_err(Box::new)
  }

  #[test]
  fn direct_invocation_is_refused() -> Result<(), Box<PredicateFailure<Run>>> {
    ensure_refused(
      extension_run(&["x"], None),
      "direct `stask x` invocation is disabled; run `just x` instead",
      "outside CI and without the `just` guard, the runner refuses direct invocation on standard error and exits one",
    )
  }

  #[test]
  fn guarded_runner_rejects_an_unknown_extension() -> Result<(), Box<PredicateFailure<Run>>> {
    ensure_refused(
      extension_run(&["x", "unknown"], Some("1")),
      "`unknown`",
      "run the way `just x` runs it, the runner reaches this repository's registry, which has no `unknown` command",
    )
  }
}
