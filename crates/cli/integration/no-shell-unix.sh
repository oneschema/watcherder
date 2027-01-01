#!/bin/bash

set -euxo pipefail

watcherder=${WATCHERDER_BIN:-watcherder}

$watcherder --backend notify -1 -n echo 'foo  bar' | grep 'foo  bar'
