# Changelog fragments

Add one Markdown file per user-visible change. Name it `<issue>.md` or
`<issue>-<suffix>.md` when an issue spans several changes. Use lowercase letters,
digits and hyphens for the suffix.

Start the file with a single level-three heading. Choose Added, Changed,
Deprecated, Removed, Fixed or Security. Follow it with a blank line and a list
of changes. Indent continuation lines by two spaces. Describe effects on the
installer author or end user. Include upgrade instructions when necessary.

```markdown
### Fixed

- Repair preserves the original type of a borrowed PATH value.
```

The maintainer collects these entries in [the changelog](../CHANGELOG.md)
and removes the released fragments during [release preparation](../docs/releasing.md).
