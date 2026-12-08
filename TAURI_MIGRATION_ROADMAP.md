# Electron-to-Tauri migration roadmap

## Goal

Make devscope usable across as many mainstream desktop operating systems as
practical, including Windows, macOS, and Linux distributions that can provide
the required runtime and webview dependencies. Preserve its Svelte experience,
local-first behavior, scan results, security, and release reliability.
Cross-platform availability is the primary goal; reducing app size or RAM use
is not a migration requirement.

Distinguish officially supported targets (built, installed, and smoke-tested
in CI or release validation) from additional compatible environments where
users can run the app if they provide its documented dependencies. Aim for
broad compatibility, but do not promise every OS or Linux distribution without
testing its runtime, architecture, and packaging requirements.

The preferred end state is a Tauri v2 desktop shell with the existing Svelte
UI and Rust scanner/core, with no Python API process. Keep the current Electron
release working until the Tauri build meets the exit criteria below. Tauri is
the intended direction, but first verify the target platforms and compare the
work with validating the already-configured Electron bundles: a framework
switch is not inherently required to publish on macOS or Linux.

## Phase 0: Establish a baseline

- Record the current app size as approximately 391 MB (user-reported; clarify
  whether this is the installer, installed footprint, or unpacked build).
- Record RAM use as approximately 0.1% (user-reported; record the machine,
  workload, and whether this is process or system memory if it is measured
  again). Current resource use is considered good, not a reason to migrate.
- Preserve a repeatable scan-result baseline for regression testing. Startup,
  memory, and size can be measured for comparison, but are not target metrics.
- Capture the current API request/response shapes and behavior for folder
  analysis, duplicates, workspaces, scans, and secret findings.
- Inventory Electron-only behavior: folder selection, known folders, reveal in
  file manager, process lifecycle, update checks, installer behavior, CSP, and
  permission restrictions.
- Current documented platform status: Windows 10/11 is tested. Electron
  packaging is configured for macOS DMG and Linux AppImage/deb, but those
  platforms are not yet tested and the release workflow currently builds
  Windows only.
- Initial target proposal: Windows 10/11, a universal macOS app (Intel and
  Apple Silicon), and Linux on x86_64 and ARM64, including Arch-based and
  other widely used distributions where dependencies are available.
- Still to decide: minimum supported macOS version; representative Linux
  distributions and release/version policy; Linux delivery/installation
  methods; and whether Windows ARM64 is in scope. Document required
  webview/runtime dependencies and installation experience for each official
  Linux target.
- Build and smoke-test the existing Electron app on at least one intended
  macOS and Linux target, or estimate that work alongside the Tauri prototype.
  Use the result to understand whether Tauri solves a concrete platform
  limitation or whether the existing configured targets only need validation.

The current UI is already Svelte and already built with Vite. Svelte is
compatible with Tauri: Vite compiles the Svelte app to static frontend assets,
and Tauri hosts those assets in its native webview. The migration does not
require replacing Svelte or Vite; it does require replacing Electron-specific
bridge calls (for example `window.devscope`) with Tauri commands.

**Exit:** A behavior checklist is repeatable; official platform versions,
architectures, representative Linux distributions and delivery methods are
agreed; compatibility expectations are documented; and the team has compared
the existing Electron targets with a Tauri path. No size or RAM threshold is
required.

## Phase 1: Cross-platform Tauri vertical-slice prototype

- Add a Tauri v2 app alongside Electron; do not remove or alter the existing
  release path.
- Build the existing Svelte UI with Vite and load it in a Tauri window.
- Implement one representative Rust command, such as folder analysis, and
  invoke it from the UI.
- Build and smoke-test a packaged prototype on Windows, a universal macOS
  target, and representative Linux distributions on each intended
  architecture, including Arch-based Linux; verify native webview
  prerequisites and installation experience.
- Confirm the prototype can access the user's chosen folders and scan the same
  representative data with results matching the baseline.

**Go/no-go:** Continue if Tauri can be built, installed, and used reliably on
the agreed platforms and offers a maintainable release path. If it does not,
compare the concrete blocker against validating and releasing the existing
Electron targets before committing to a full rewrite.

### Phase 1 progress

- [x] Tauri v2 app added beside Electron, using the existing Vite/Svelte UI.
- [x] Rust folder-analysis command connected directly to the existing scanner.
- [x] Windows x64 NSIS installer built.
- [x] Install and smoke-test the Windows package (user-confirmed folder
      analysis completed; Windows version not recorded).
- [ ] Build and smoke-test a universal macOS package.
- [ ] Build and smoke-test Linux packages on x86_64 and ARM64, including an
      Arch-based distribution.

The Windows preview successfully analyzed the user's Desktop, reporting
156,604 files, 9.2 GB, and 9 code projects. This validates the Windows
prototype path, not the full application's feature set. Preview installer or
installed size is not comparable to the complete Electron app. The Phase 1
gate remains closed until the installed prototype has been used successfully
on each agreed platform. Do not start Phase 2 before then.

## Phase 2: Make the Rust core callable without Python

- Separate scanner functionality from the PyO3-facing module so the same core
  can be called by Tauri and, temporarily, by the existing Python API.
- Move Python bridge behavior into Rust where needed, including path
  validation/normalization and Git status collection.
- Preserve the existing result shapes and semantics for all five operations:
  folder analysis, duplicate detection, workspace discovery, project scanning,
  and secret detection.
- Retain the Python binding and API temporarily so existing tests and the
  Electron app continue to work during the migration.
- Add focused Rust tests for new orchestration and Git behavior, including
  unsafe repository configuration handling.

**Exit:** Both the old API and a Rust caller can use the shared core, and
existing API tests and scanner tests pass unchanged or with justified updates.

## Phase 3: Implement Tauri commands and native features

- Expose the scanner operations as typed Tauri commands with explicit
  request/response types and user-visible errors.
- Replace renderer HTTP calls with Tauri `invoke` calls while keeping component
  behavior and API result shapes stable.
- Implement folder selection, Downloads/Documents/Desktop paths, and
  show-in-file-manager behavior using Tauri plugins or native Rust code.
- Remove the random-port local HTTP server and its token only after no UI
  operation depends on it.
- Configure Tauri capabilities narrowly: permit only required commands,
  dialogs, and filesystem/shell integrations. Keep navigation, remote content,
  and unneeded OS permissions disabled.
- Preserve hostile-folder protections. In particular, analyzing a repository
  must not execute hooks, filters, fsmonitor programs, or other commands from
  its Git configuration.

**Exit:** The Tauri UI supports every current user workflow, with no Python
process or localhost API required for analysis.

## Phase 4: Packaging, updates, and release pipeline

- Replace `electron-builder` packaging with Tauri bundling and update the
  project build scripts and developer instructions.
- Decide and document WebView prerequisites, installer behavior, app identity,
  signing, and update distribution for each supported OS.
- Replace `electron-updater` with a tested Tauri update mechanism. Require
  signed update metadata/artifacts and retain graceful offline behavior.
- Update GitHub Actions to build and test each platform that is advertised.
  Keep unsupported platform release targets disabled until they pass.
- Verify installer provenance/attestation still covers the distributed
  artifacts and update signing secrets are handled only by CI.

**Exit:** A clean CI build produces installable artifacts, and an installed app
can launch, analyze a folder, upgrade, and recover gracefully when offline.

## Phase 5: Cross-platform verification and rollout

- Run the scanner, UI, and end-to-end smoke tests on Windows, macOS, and Linux
  for every platform intended for release.
- Validate folder dialogs, OS folder resolution, file reveal, path edge cases,
  app quit behavior, and updates on each platform.
- Repeat the Phase 0 scan-result checks and record platform-specific startup,
  memory, and package size for reference, not as release gates.
- Publish a Tauri preview alongside the existing Electron release; collect
  feedback and fix migration regressions.
- Promote Tauri to the default release only after the acceptance criteria pass.

**Exit:** All advertised platforms pass their smoke tests; scan outputs match
the baseline; and security and release checks pass.

## Phase 6: Remove Electron and Python desktop packaging

- Remove Electron main/preload code, Electron dependencies, and
  `electron-builder` configuration.
- Remove the frozen API build, Python desktop runtime dependencies, and
  watchdog only after no supported workflow uses them.
- Remove obsolete CI/release steps and update the architecture, setup, build,
  and security documentation.
- Keep the Python API only if it remains an intentionally supported standalone
  interface; otherwise remove it in a separate, reviewed change.

**Exit:** Clean checkout can build and test the supported application without
Electron or the Python API, and release documentation matches the shipped app.

## Acceptance checklist

- [ ] All existing UI workflows work without Electron or the Python API.
- [ ] Scanner behavior and response data match the current app on the same
      representative folders.
- [ ] Git inspection of untrusted repositories retains the current protections.
- [ ] Tauri command permissions and content policy are minimal and documented.
- [ ] Officially supported OS versions/architectures and representative Linux
      distributions/delivery methods are explicitly listed; additional
      compatible environments and their required dependencies are documented.
- [ ] Every advertised OS/target has a tested installer, update path, and CI
      coverage, including required system webview dependencies.
- [ ] Release artifacts retain signing and build-provenance verification.
- [ ] Electron remains available until the Tauri release satisfies all of the
      above.
