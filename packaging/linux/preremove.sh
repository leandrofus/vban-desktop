#!/bin/sh
set -e

# Skip stopping/disabling during package upgrades (Debian: "upgrade", RPM: $1 >= 1).
case "${1:-}" in
    upgrade|1|2)
        exit 0
        ;;
esac

if command -v systemctl >/dev/null 2>&1; then
    if command -v loginctl >/dev/null 2>&1; then
        loginctl list-users --no-legend 2>/dev/null | while read -r _uid user _rest; do
            [ -n "$user" ] || continue
            systemctl --user --machine="${user}@.host" disable --now vband.service >/dev/null 2>&1 || true
        done
    fi
    systemctl --global disable vband.service >/dev/null 2>&1 || true
fi
