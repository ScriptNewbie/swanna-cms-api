<?php

namespace App\Providers;

use Google\Client as GoogleClient;
use Google\Service\Drive as GoogleDrive;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\Storage;
use Illuminate\Support\Facades\URL;
use League\Flysystem\Filesystem;
use Masbug\Flysystem\GoogleDriveAdapter;
use RuntimeException;
use Illuminate\Support\ServiceProvider;

class AppServiceProvider extends ServiceProvider
{
    /**
     * Register any application services.
     */
    public function register(): void
    {
        //
    }

    /**
     * Bootstrap any application services.
     */
    public function boot(): void
    {
        // Force HTTPS URLs when behind a reverse proxy
        if ($this->app->environment('production')) {
            URL::forceScheme('https');
        }

        Storage::extend('google', function (Application $app, array $config) {
            $settings = config('services.google_drive');

            $client = new GoogleClient();
            $client->setClientId($settings['client_id']);
            $client->setClientSecret($settings['client_secret']);
            $client->setAccessType('offline');
            $client->setAccessToken($this->googleDriveAccessToken($client, $settings['refresh_token']));

            $options = [];
            if (!empty($settings['team_drive_id'])) {
                $options['teamDriveId'] = $settings['team_drive_id'];
            }

            $adapter = new GoogleDriveAdapter(new GoogleDrive($client), $config['folder'] ?? null, $options);

            return new FilesystemAdapter(new Filesystem($adapter, $config), $adapter, $config);
        });
    }

    /**
     * Exchange the refresh token for an access token, caching it so we don't
     * hit Google's OAuth endpoint on every request.
     */
    private function googleDriveAccessToken(GoogleClient $client, ?string $refreshToken): array
    {
        if (empty($refreshToken)) {
            throw new RuntimeException('GOOGLE_DRIVE_REFRESH_TOKEN is not set.');
        }

        $cacheKey = 'google_drive_access_token_' . md5($refreshToken);

        $token = Cache::get($cacheKey);
        if (is_array($token)) {
            return $token;
        }

        $token = $client->fetchAccessTokenWithRefreshToken($refreshToken);
        if (isset($token['error'])) {
            throw new RuntimeException(
                'Google Drive token refresh failed: ' . ($token['error_description'] ?? $token['error'])
            );
        }

        // Keep the refresh token in the payload so the client can refresh by itself if needed.
        $token['refresh_token'] = $refreshToken;

        Cache::put($cacheKey, $token, max(60, ($token['expires_in'] ?? 3600) - 300));

        return $token;
    }
}
