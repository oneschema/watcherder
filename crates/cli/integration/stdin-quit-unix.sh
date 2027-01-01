#!/bin/bash

set -euxo pipefail

watcherder=${WATCHERDER_BIN:-watcherder}

timeout -s9 30s sh -c "sleep 10 | $watcherder --backend notify --stdin-quit echo"
