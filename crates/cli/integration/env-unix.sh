#!/bin/bash

set -euxo pipefail

watcherder=${WATCHERDER_BIN:-watcherder}

$watcherder --backend notify -1 --env FOO=BAR echo '$FOO' | grep BAR
