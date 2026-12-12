# Agent instructions for rcal

## Versioning

Use Arktaria’s date-based SemVer format, `YY.M.DDnn`, matching
`x-reading-log`. Use the two-digit year, the unpadded month, and the day
followed by a two-digit release counter. Start the counter at `01` each day
and increment it for each additional release that day.

`DDnn` is a single numeric SemVer component, so omit the leading zero on
days 1–9. For example, `26.12.301` is the first release on 3 December 2026;
`26.12.1101` and `26.12.1102` are the first and second on 11 December 2026.

To bump the version, edit `[package].version` in `Cargo.toml` and run
`cargo check --offline` to sync `Cargo.lock` without upgrading dependencies.
Commit both files together. `rcal --version` reports the version from the
Cargo manifest.

## Publishing a release

Set the `HOMEBREW_TAP_TOKEN` Actions secret in `tfmalt/rcal` once, using a
fine-grained GitHub token with Contents read/write access to only
`tfmalt/homebrew-tap`. The token must be able to push to its `main` branch.

After pushing the version commit, tag that commit with `v` followed by the
exact Cargo version and push the tag:

```sh
tag="v$(cargo metadata --no-deps --format-version 1 | jq -r '.packages[0].version')"
git tag "$tag"
git push origin "$tag"
```

`.github/workflows/release.yml` tests and packages four native binaries,
publishes the archives and `SHA256SUMS`, then generates `Formula/rcal.rb`
from `scripts/rcal.rb.in` in the tap. If only the tap update fails, fix
the credentials or push permissions and rerun the failed job in Actions.

## Adding holiday calendars

To add another country, define its ISO country code alias and implement its
rules in `src/holidays.rs`. The renderer accepts dated holiday names without
requiring layout changes. Start with national holidays from an official source
and verify fixed dates, movable dates, substitute days, and overlapping holidays
against published calendars. Account for changes in the law and regional
holidays when a country needs them.

## Adding red-day conventions

Which weekdays print red is a local calendar custom, not a property of the
weekend. Add a region to `tones_for_region` in `src/locale.rs` only after
checking published or printed calendars from that region, and add a unit test
for it. Locales without an entry keep a muted weekend and have no red days.
