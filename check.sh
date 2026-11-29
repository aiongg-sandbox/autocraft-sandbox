#!/bin/sh
# The test suite of the sandbox: passes when greet.txt says hello and the README documents the check.
grep -q hello greet.txt && grep -q "^## Check$" README.md
