#!/bin/sh
# SPDX-License-Identifier: MPL-2.0
# Both packages expose the same command on the host. Never ask clients to
# remember an AppImage mount point or the Flatpak sandbox's /app prefix.
set -eu
entry=$(readlink -f -- "$0")
home=$(dirname -- "$entry")/../lib/rekala-studio
if [ "${1-}" = --mcp-stdio ]; then
    shift
    exec "$home/Runtime/bin/python3" -I -B "$home/Runtime/Tools/bridge/rekala_mcp.py" "$@"
fi
exec "$home/rekala-studio" "$@"
