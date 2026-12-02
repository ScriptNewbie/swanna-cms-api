#!/bin/sh
set -e

cd /var/www/html

# Recreate storage subdirectories in case an empty volume was mounted.
mkdir -p storage/app/files storage/app/announcements storage/app/announcements_archive storage/logs

if [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
    app migrate --force
fi

exec app
