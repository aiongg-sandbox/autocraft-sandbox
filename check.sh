#!/bin/sh
# The test suite of the sandbox: passes when greet.txt says hello, no line of it starts with "hi", the README documents the check, and notes.txt keeps the word notes.
# A missing hello is reported in the form of a named test failure, so a failure can be told apart from another.
if ! grep -q hello greet.txt; then echo "thread 'greeting' panicked at src/greet.rs:1:1:"; echo "greet.txt does not say hello"; exit 1; fi
grep -q hello greet.txt && ! grep -q "^hi" greet.txt && grep -q "^## Check$" README.md && grep -q notes notes.txt
