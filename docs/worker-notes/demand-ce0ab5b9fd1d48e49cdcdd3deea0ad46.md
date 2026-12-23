Will inspect the Java binding, release matrix, and gate before changing the packaging.
Will add jar-native loading, Maven metadata and the platform build/publish workflow within the task paths.
Will first exercise a failing packaging check, then verify the jar replay and full offline gate.
Initial workflow test fails as expected: maven.yml is absent; existing compile-error, warning, and page checks pass. Next implement packaging and loader checks.
Added failing unsupported-platform check, then implemented normalized platform jar paths and an arena shutdown hook that unloads before deleting. Maven metadata now matches Cargo 0.1.2 with source/javadoc attachments.
- 2026-12-23T09:16:06Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: docs/worker-notes/demand-ce0ab5b9fd1d48e49cdcdd3deea0ad46.md, java/pom.xml, java/src/main/java/com/ricemath/gum/Native.java, java/src/test/java/com/ricemath/gum/ErrorsTest.java, tests/gate-java.mjs.
Implemented offline jar assembly, metadata validation, replay, unsupported-platform diagnostic and shutdown cleanup checks in the gate. Workflow builds all five C-release targets, combines natives, replays that artifact on each runner, and gates Central signing/upload on tags and successful replay.
Focused workflow checks pass (5 tests). Native release build succeeds; jar replay and full gate are running. Checking javadoc locally without fetching Maven plugins.
Jar-only tests pass: 915 f64 and 898 f32 fixture rows, all 89 API functions, errors, threads, missing-platform diagnostics, and empty temp directory after shutdown. Added mutation checks for Maven metadata and offline mocked Central existing-version/missing-secret/bundle-upload paths.
Javadoc generation passes (only existing documentation warnings). Full gate has passed prerequisites, action pins, formatting, clippy, and shell lint; Rust tests are compiling. No network or credentials used in the offline publish tests.
