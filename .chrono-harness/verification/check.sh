#!/bin/sh
/bin/sh "$(/usr/bin/dirname "$0")/test-bootstrap-path.sh" || exit $?
exec /bin/sh "$(/usr/bin/dirname "$0")/launch.sh" template-host --proof "$0" "$@"
