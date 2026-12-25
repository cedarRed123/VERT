# Starts the VERT worker on the Tailscale address. The token is read from a
# git-ignored file next to this script, so it never sits in the task definition.
$ErrorActionPreference = "Stop"
$dir = Split-Path -Parent $MyInvocation.MyCommand.Path
$env:WORKER_TOKEN = (Get-Content (Join-Path $dir ".worker-token-local") -Raw).Trim()
$env:WORKER_CORS_ORIGINS = "https://dell3150.tail99bebc.ts.net:8444"
& (Join-Path $dir "target\release\vert-worker.exe") serve --bind 100.93.105.21:8080
