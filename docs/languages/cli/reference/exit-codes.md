---
title: fatoora Exit Codes
description: What the exit codes of fatoora validate mean, for scripts and CI jobs.
---

# Exit codes

Every command returns `0` when it works. `validate` has more codes, so a script can
tell a bad invoice from a check that did not run.

## With `--profile zatca`

| Code | Meaning |
| --- | --- |
| `0` | Valid. There may still be warnings. |
| `2` | Not valid. Also returned for a mistake in the command's options; then there is no report. |
| `3` | The check could not run, for example because the file is missing. |
| `4` | Incomplete. Usually `--previous-invoice-hash` is missing. |

## With the default schema check

| Code | Meaning |
| --- | --- |
| `0` | Valid. It prints `OK`. |
| `1` | Not valid, or the file could not be read. |
| `2` | A mistake in the command's options. |

With `--format json`, an invoice that is not valid gives `2`, and a file that could not be read
gives `3`, as with `--profile zatca`.

## In a script

```sh
if fatoora validate --invoice signed.xml --profile zatca --format json \
  --previous-invoice-hash "$PREVIOUS_HASH" > report.json
then
  echo "Valid"
else
  echo "Stopped with code $?"
fi
```
