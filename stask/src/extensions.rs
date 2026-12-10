//! Consumer-owned registry for `just x <name>` commands.

/// Nightly-toolchain gate for the feature that the standard gates exclude.
mod nightly;

use bpaf::Parser as _;
use bpaf::pure;
use strict_standard::Workspace;
use template_core::cli::context::CommandContext;
use template_stask::ExtensionCommandRegistrationError;
use template_stask::ExtensionCommandSet;
use template_stask::RegistryError;

/// Every repository-specific extension command.
#[derive(Clone, Copy, Debug)]
pub enum ProjectCommand {
  /// Lint and test every feature on the nightly toolchain.
  Nightly,
}

/// Failure to register this repository's extension commands.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum RegistrationError {
  /// One nested command has invalid metadata.
  #[error(transparent)]
  Command(#[from] Box<ExtensionCommandRegistrationError<(), ProjectCommand>>),
  /// The `x` router rejected the complete command set.
  #[error(transparent)]
  Registry(#[from] Box<RegistryError<ProjectCommand>>),
}

/// Run one parsed repository command.
#[allow(
  clippy::single_call_fn,
  reason = "the registry takes one handler, and this one keeps the match over project commands exhaustive"
)]
fn execute(command: ProjectCommand, context: &CommandContext<impl Workspace>) -> template_core::Result<()> {
  match command {
    ProjectCommand::Nightly => nightly::run(context),
  }
}

/// Build this repository's extension registry.
///
/// # Errors
///
/// Returns the registration error if a nested command or the `x` router has invalid metadata.
#[allow(
  clippy::single_call_fn,
  reason = "this module owns the registration of repository-specific extension commands"
)]
pub fn commands() -> Result<ExtensionCommandSet, RegistrationError> {
  let nightly = template_stask::extension_command(
    "nightly",
    "Lint and test every feature on the nightly toolchain",
    pure(()).to_options(),
    |()| ProjectCommand::Nightly,
  )
  .map_err(Box::new)?;
  template_stask::registry("strict-proc-macro-error extensions", vec![nightly], execute).map_err(Into::into)
}
