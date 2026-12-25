<!-- Do not edit; generated file. -->

# Worked `just x` Extension Command

The repository registers `nightly` under `just x`. Keep that command, its fail-fast behavior, and its tests when adding a second command. The installed `template` binary owns standard workflows.

This example adds `just x release-notes -- --since <REF>` without changing the `justfile`, the installed catalog, or any reusable workflow crate.

## Add the parser dependency

Reuse the dependencies in the independent `stask/Cargo.toml` when adding a command beside `nightly`. Keep `publish = false` on the runner. Use the same `bpaf` and `template-core` sources as `template-stask` so the parser and handler share types with the runner. Keep `strict-standard` for the command's workspace and process contracts. Use `thiserror` for typed registration errors.

```toml
[dependencies]
bpaf = { version = "0.10.1", registry = "cargo-strict", default-features = false }
strict-standard = { version = "0.5.3", registry = "cargo-strict" }
template-core = { version = "0.17.1", registry = "cargo-strict" }
template-stask = { version = "0.17.1", registry = "cargo-strict" }
thiserror = { version = "2.1.2", registry = "cargo-upgrade" }
```

Keep the upgrade runtime with its exact upgrade derive. Once the strict runtime and a compatible derive are available, select `cargo-strict` for the runtime and let its `~2.1.2` requirement select the derive. Redirect incoming requests for the runtime, remove any same-index redirects, and refresh the runner lock.

## Register the command

Add the parser, command variant, and handler to the existing registry in `stask/src/extensions.rs`. Keep the existing commands and their tests. The example shows the new command in isolation.

```rust
//! Consumer-owned registry for `just x <name>` commands.

use bpaf::Parser as _;
use bpaf::construct;
use bpaf::long;
use template_core::cli::output::plain;
use template_stask::ExtensionCommandRegistrationError;
use template_stask::ExtensionCommandSet;
use template_stask::RegistryError;

/// Arguments accepted by the release-note extension.
#[derive(Clone, Debug)]
pub struct ReleaseNotes {
  /// Base Git reference to compare against.
  since: String,
}

/// Every repository-specific extension command.
#[derive(Clone, Debug)]
pub enum ProjectCommand {
  /// Generate release notes from Git history.
  ReleaseNotes(ReleaseNotes),
}

/// Registration failures retain the parser or registry that was rejected.
#[derive(Debug, thiserror::Error)]
pub enum RegistrationError {
  /// The release-note parser could not be registered.
  #[error(transparent)]
  Parser(Box<ExtensionCommandRegistrationError<ReleaseNotes, ProjectCommand>>),
  /// The extension router could not be built.
  #[error(transparent)]
  Registry(Box<RegistryError<ProjectCommand>>),
}

/// Build the repository extension registry.
///
/// # Errors
///
/// Returns a typed metadata or duplicate-name error before runner construction.
pub fn commands() -> Result<ExtensionCommandSet, RegistrationError> {
  let since = long("since")
    .help("Base Git reference to compare against")
    .argument::<String>("REF")
    .fallback("HEAD".to_owned());
  let options = construct!(ReleaseNotes {
    since
  })
  .to_options();
  let release_notes = template_stask::extension_command(
    "release-notes",
    "Generate release notes from Git history",
    options,
    ProjectCommand::ReleaseNotes,
  )
  .map_err(|error| RegistrationError::Parser(Box::new(error)))?;

  template_stask::registry(
    "strict-proc-macro-error extensions",
    vec![release_notes],
    |command, context| match command {
      ProjectCommand::ReleaseNotes(ReleaseNotes {
        since,
      }) => context.stdout(&plain(format!(
        "building release notes since {since} from {}",
        context.invocation_dir().display()
      ))),
    },
  )
  .map_err(RegistrationError::Registry)
}
```

## Run the extension

The existing recipe forwards the directory from which `just` was invoked and places extension-owned dashed options after the passthrough separator:

```bash
just x release-notes -- --since v1.2.0
```

Per-command help and parser failures use the shared `bpaf` renderer:

```bash
just x release-notes -- --help
```

Direct `stask` invocation remains guarded. Use `just x` locally; CI may invoke the extension runner with its existing `CI` signal.
