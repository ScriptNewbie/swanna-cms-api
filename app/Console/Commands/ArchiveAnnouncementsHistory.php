<?php

namespace App\Console\Commands;

use Illuminate\Console\Command;
use Illuminate\Support\Facades\Storage;
use Throwable;

class ArchiveAnnouncementsHistory extends Command
{
    protected $signature = 'announcements:archive-history
                            {--delete : Delete each local file after it was uploaded successfully}';

    protected $description = 'Upload announcements history kept locally (announcements/historia) to the Google Drive archive';

    public function handle(): int
    {
        $local = Storage::disk('announcements');
        $remote = Storage::disk('announcements_archive');

        $failed = false;

        foreach ($local->files('historia') as $path) {
            $name = basename($path);
            if (str_starts_with($name, '.')) {
                continue; // .gitignore etc.
            }

            try {
                if ($remote->exists($name)) {
                    $this->line("  skip  {$name} (exists)");
                } else {
                    $stream = $local->readStream($path);
                    try {
                        $remote->writeStream($name, $stream);
                    } finally {
                        if (is_resource($stream)) {
                            fclose($stream);
                        }
                    }
                    $this->line("  copy  {$name}");
                }
            } catch (Throwable $e) {
                $this->error("  FAIL  {$name}: {$e->getMessage()}");
                $failed = true;
                continue;
            }

            if ($this->option('delete')) {
                $local->delete($path);
            }
        }

        $this->info($failed ? 'Finished with errors.' : 'Done.');

        return $failed ? self::FAILURE : self::SUCCESS;
    }
}
