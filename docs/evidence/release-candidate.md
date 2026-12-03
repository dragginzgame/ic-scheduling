# Release qualification and recovery

[Release scope](../design/release-scope.md) · [Current qualification](../../qualification/README.md) · [Release changelogs](../../CHANGELOG.md)

The [historical delivery record](https://github.com/dragginzgame/ic-scheduling/blob/f314881d14a7af33639238c83def68ee9736b692/docs/evidence/release-candidate.md)
retains prior release checksums, qualification observations, and recovery details.

If Jobs archive admission stops after Timers has been published, check whether the extracted Jobs manifest can resolve the exact Timers archive from the offline cache. In the recorded recovery, a locked fetch against that manifest supplied the missing archive. Resume the same batch with its retained qualification and verify registry state before retrying an upload.
