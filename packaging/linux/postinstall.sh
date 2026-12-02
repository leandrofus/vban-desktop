#!/bin/sh
set -e

if command -v systemctl >/dev/null 2>&1; then
    systemctl --global enable vband.service >/dev/null 2>&1 || true

    # Reload and start/restart the user service for currently logged-in users.
    if command -v loginctl >/dev/null 2>&1; then
        loginctl list-users --no-legend 2>/dev/null | while read -r _uid user _rest; do
            [ -n "$user" ] || continue
            systemctl --user --machine="${user}@.host" daemon-reload >/dev/null 2>&1 || true
            systemctl --user --machine="${user}@.host" enable vband.service >/dev/null 2>&1 || true
            systemctl --user --machine="${user}@.host" restart vband.service >/dev/null 2>&1 || true
        done
    elif [ -n "${SUDO_USER:-}" ]; then
        systemctl --user --machine="${SUDO_USER}@.host" daemon-reload >/dev/null 2>&1 || true
        systemctl --user --machine="${SUDO_USER}@.host" enable vband.service >/dev/null 2>&1 || true
        systemctl --user --machine="${SUDO_USER}@.host" restart vband.service >/dev/null 2>&1 || true
    fi
fi

if command -v update-desktop-database >/dev/null 2>&1; then
    update-desktop-database -q /usr/share/applications || true
fi
