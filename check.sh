#!/bin/sh
# The test suite of the sandbox: passes when greet.txt says hello, no line of it starts with "hi", and the README documents the check.
grep -q hello greet.txt && ! grep -q "^hi" greet.txt && grep -q "^## Check$" README.md && grep -q notes notes.txt
