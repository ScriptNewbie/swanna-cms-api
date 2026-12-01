<?php

namespace Tests\Feature;

use App\Models\User;
use Illuminate\Filesystem\FilesystemAdapter;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Illuminate\Http\UploadedFile;
use Illuminate\Support\Facades\Storage;
use RuntimeException;
use Tests\TestCase;

class AnnouncementsArchiveTest extends TestCase
{
    use RefreshDatabase;

    protected function setUp(): void
    {
        parent::setUp();

        Storage::fake('announcements');
        Storage::disk('announcements')->put('ogloszenia.pdf', 'old');
        Storage::disk('announcements')->put('next.pdf', 'next');
    }

    private function failingArchive(): void
    {
        $archive = $this->mock(FilesystemAdapter::class);
        $archive->shouldReceive('writeStream')->andThrow(new RuntimeException('Drive down'));
        Storage::set('announcements_archive', $archive);
    }

    public function test_upload_archives_current_file_to_drive(): void
    {
        Storage::fake('announcements_archive');

        $this->actingAs(User::factory()->create(['admin' => true]))
            ->post('/announcements', ['file' => UploadedFile::fake()->create('a.pdf', 10, 'application/pdf')])
            ->assertSessionHasNoErrors();

        $archived = Storage::disk('announcements_archive')->files();
        $this->assertCount(1, $archived);
        $this->assertSame('old', Storage::disk('announcements_archive')->get($archived[0]));
        $this->assertNotSame('old', Storage::disk('announcements')->get('ogloszenia.pdf'));
        $this->assertFalse(Storage::disk('announcements')->exists('historia'));
    }

    public function test_upload_keeps_current_file_when_archiving_fails(): void
    {
        $this->failingArchive();

        $this->actingAs(User::factory()->create(['admin' => true]))
            ->post('/announcements', ['file' => UploadedFile::fake()->create('a.pdf', 10, 'application/pdf')])
            ->assertSessionHasErrors('archive');

        $this->assertSame('old', Storage::disk('announcements')->get('ogloszenia.pdf'));
    }

    public function test_next_as_current_keeps_files_when_archiving_fails(): void
    {
        $this->failingArchive();

        $this->actingAs(User::factory()->create(['admin' => true]))
            ->put('/announcements/next-as-current')
            ->assertSessionHasErrors('archive');

        $this->assertSame('old', Storage::disk('announcements')->get('ogloszenia.pdf'));
        $this->assertSame('next', Storage::disk('announcements')->get('next.pdf'));
    }

    public function test_next_as_current_archives_and_promotes_next(): void
    {
        Storage::fake('announcements_archive');

        $this->actingAs(User::factory()->create(['admin' => true]))
            ->put('/announcements/next-as-current')
            ->assertSessionHasNoErrors();

        $this->assertCount(1, Storage::disk('announcements_archive')->files());
        $this->assertSame('next', Storage::disk('announcements')->get('ogloszenia.pdf'));
        $this->assertFalse(Storage::disk('announcements')->exists('next.pdf'));
    }
}
