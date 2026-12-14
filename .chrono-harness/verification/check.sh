#!/bin/sh
exec /bin/sh "$(/usr/bin/dirname "$0")/launch.sh" template-host --proof "$0" "$@"
