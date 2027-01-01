#!/bin/bash

set -euxo pipefail

watcherder=${WATCHERDER_BIN:-watcherder}
test_socketfd=${TEST_SOCKETFD_BIN:-watcherder-test-socketfd}

$watcherder --backend notify --socket 18080 -1 -- $test_socketfd tcp
$watcherder --backend notify --socket udp::18080 -1 -- $test_socketfd udp
$watcherder --backend notify --socket 18080 --socket 28080 -1 -- $test_socketfd tcp tcp
$watcherder --backend notify --socket 18080 --socket 28080 --socket udp::38080 -1 -- $test_socketfd tcp tcp udp

if [[ "$TEST_PLATFORM" = "linux" ]]; then
	$watcherder --backend notify --socket 127.0.1.1:18080 -1 -- $test_socketfd tcp
fi
