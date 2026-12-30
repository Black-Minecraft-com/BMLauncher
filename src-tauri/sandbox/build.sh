#!/bin/bash
set -e
cd "$(dirname "$0")"
asm="$1"
commons="$2"
out="$(mktemp -d)"
trap 'rm -rf "$out"' EXIT
javac --release 8 -Xlint:-options -cp "$asm" -d "$out" Agent.java Check.java
java -cp "$asm;$commons" Pack.java "$asm" "$out" bm-box.jar ASM-LICENSE.txt
