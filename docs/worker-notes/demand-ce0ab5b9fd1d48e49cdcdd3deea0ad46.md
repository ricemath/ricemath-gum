Will inspect the Java binding, release matrix, and gate before changing the packaging.
Will add jar-native loading, Maven metadata and the platform build/publish workflow within the task paths.
Will first exercise a failing packaging check, then verify the jar replay and full offline gate.
Initial workflow test fails as expected: maven.yml is absent; existing compile-error, warning, and page checks pass. Next implement packaging and loader checks.
Added failing unsupported-platform check, then implemented normalized platform jar paths and an arena shutdown hook that unloads before deleting. Maven metadata now matches Cargo 0.1.2 with source/javadoc attachments.
