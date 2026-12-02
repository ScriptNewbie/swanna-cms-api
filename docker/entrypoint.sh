#!/bin/sh
set -e

cd /var/www/html

# Recreate storage subdirectories in case an empty volume was mounted.
mkdir -p storage/app/public storage/app/files storage/app/announcements \
    storage/framework/cache/data storage/framework/sessions storage/framework/views \
    storage/logs
chown -R www-data:www-data storage bootstrap/cache

if [ "${RUN_MIGRATIONS:-true}" = "true" ]; then
    php artisan migrate --force --no-interaction
fi

# Config comes from runtime environment variables, so cache it at start.
php artisan optimize
chown -R www-data:www-data bootstrap/cache storage/framework

php-fpm -F &
fpm_pid=$!
nginx -g 'daemon off;' &
nginx_pid=$!

shutdown() {
    kill -TERM "$nginx_pid" "$fpm_pid" 2>/dev/null || true
    wait "$nginx_pid" "$fpm_pid" 2>/dev/null || true
    exit 0
}
trap shutdown TERM INT QUIT

# Exit (so the orchestrator restarts the container) if either process dies.
while kill -0 "$fpm_pid" 2>/dev/null && kill -0 "$nginx_pid" 2>/dev/null; do
    sleep 2 &
    wait $! || true
done

echo "php-fpm or nginx exited, stopping container" >&2
kill -TERM "$nginx_pid" "$fpm_pid" 2>/dev/null || true
wait 2>/dev/null || true
exit 1
