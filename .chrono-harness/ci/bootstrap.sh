#!/bin/sh
exec /bin/sh "$(/usr/bin/dirname "$0")/../verification/launch.sh" ci-bootstrap "$0" "$@"
