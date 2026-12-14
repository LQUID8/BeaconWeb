#!/usr/bin/env bash
set -euo pipefail

export DISPLAY=:1
export WEBKIT_DISABLE_DMABUF_RENDERER=1
export XDG_RUNTIME_DIR=/tmp/runtime-root
mkdir -p "$XDG_RUNTIME_DIR" /root/.local/share/io.github.lquid8.beaconweb /root/Downloads
chmod 700 "$XDG_RUNTIME_DIR"

# Start virtual framebuffer
Xvfb :1 -screen 0 1366x840x24 -ac +extension GLX +render -noreset &
sleep 1

# Start D-Bus session (needed for GTK, single-instance, and tray)
eval "$(dbus-launch --sh-syntax)"

# Start lightweight window manager + system tray panel
openbox &
tint2 &
sleep 1

# Start VNC server (localhost-only inside container; exposed via noVNC)
x11vnc -display :1 -forever -shared -rfbport 5900 -nopw -quiet &

# Start noVNC web proxy on port 6080
websockify --web=/usr/share/novnc/ 6080 localhost:5900 &

# Launch BeaconWeb and restart it if it ever exits cleanly/unexpectedly
while true; do
  beaconweb || true
  sleep 2
done
