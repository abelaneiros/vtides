#!/bin/bash
set -u
cases=$1
raw=$2
only=${3:-}
cd /work
while IFS=$'\t' read -r name args; do
  [ -z "$name" ] && continue
  case "$name" in \#*) continue;; esac
  if [ -n "$only" ] && [ "$only" != "$name" ]; then continue; fi
  rm -f out.txt stdout.txt
  eval "set -- $args"
  xvfb-run -a wine wxtide32.exe "$@" -textfile out.txt > stdout.txt 2>/dev/null &
  pid=$!
  last=-1; stable=0
  for i in $(seq 1 60); do
    sleep 1
    size=$(( $(stat -c %s out.txt 2>/dev/null || echo 0) + $(stat -c %s stdout.txt 2>/dev/null || echo 0) ))
    if [ "$size" = "$last" ] && [ "$size" -gt 0 ]; then stable=$((stable+1)); else stable=0; fi
    last=$size
    [ $stable -ge 3 ] && break
  done
  kill $pid 2>/dev/null; wineserver -k 2>/dev/null; wait $pid 2>/dev/null
  cp out.txt "$raw/$name.file" 2>/dev/null || : > "$raw/$name.file"
  cp stdout.txt "$raw/$name.stdout" 2>/dev/null || : > "$raw/$name.stdout"
  echo "$name: $(stat -c %s "$raw/$name.file") + $(stat -c %s "$raw/$name.stdout") bytes"
done < "$cases"
