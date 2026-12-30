#!/bin/bash
args=()
for arg in "$@"; do
 case "$arg" in
 -lmsvcrt|-lgcc*|-lmingw*|-l:libpthread.a|-nodefaultlibs) ;;
 *) args+=("$arg");;
 esac
done
exec "$CELER_ZIG" c++ -target x86_64-windows-gnu -static "${args[@]}"
