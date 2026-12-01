<?php

namespace App\Http\Controllers;

use Inertia\Inertia;
use Illuminate\Http\Request;
use Illuminate\Support\Str;
use Illuminate\Support\Facades\Log;
use Illuminate\Support\Facades\Storage;
use App\Models\CustomButtonSetting;

class AnnouncementsController extends Controller
{
    private $disk = 'announcements';
    private $archiveDisk = 'announcements_archive';
    private $currentFile = 'ogloszenia.pdf';
    private $nextFile = 'next.pdf';

    public function index()
    {
        $customButtonSettings = CustomButtonSetting::getSettings();

        return Inertia::render('Announcements/Index', [
            "nextAvailable" => Storage::disk($this->disk)->exists($this->nextFile),
            "customButtonSettings" => $customButtonSettings
        ]);
    }

    public function store(Request $request)
    {
        $request->validate([
            'file' => 'required|file|mimes:pdf'
        ]);

        if (!$this->archiveCurrent()) {
            return $this->archiveFailed();
        }

        $file = $request->file('file');
        Storage::disk($this->disk)->putFileAs('', $file, $this->currentFile);

        return redirect()->back()->with('success', 'File uploaded and managed successfully!');
    }

    public function storeNext(Request $request)
    {
        $request->validate([
            'file' => 'required|file|mimes:pdf'
        ]);

        $file = $request->file('file');
        Storage::disk($this->disk)->putFileAs('', $file, $this->nextFile);

        return redirect()->back()->with('success', 'File uploaded successfully!');
    }

    public function nextAsCurrent()
    {
        if (!Storage::disk($this->disk)->exists($this->nextFile)) {
            return redirect()->back()->withErrors(["next" => "Nie ma jeszcze ogłoszeń z następnego tygodnia!"]);
        }

        if (!$this->archiveCurrent()) {
            return $this->archiveFailed();
        }

        // Move next file to current
        Storage::disk($this->disk)->move($this->nextFile, $this->currentFile);

        return redirect()->back()->with('success', 'Files managed successfully!');
    }

    /**
     * Upload the current announcements to the Google Drive archive and only
     * then remove them from local storage. Returns false (leaving the local
     * file untouched) when the upload fails.
     */
    private function archiveCurrent(): bool
    {
        $local = Storage::disk($this->disk);

        if (!$local->exists($this->currentFile)) {
            return true;
        }

        $historyFilename = date("d-m-Y") . '-' . Str::random(5) . '.pdf';

        $stream = null;
        try {
            $stream = $local->readStream($this->currentFile);
            if (!is_resource($stream)) {
                throw new \RuntimeException("Unable to read {$this->currentFile}.");
            }

            if (!Storage::disk($this->archiveDisk)->writeStream($historyFilename, $stream)) {
                throw new \RuntimeException("Upload of {$historyFilename} returned false.");
            }
        } catch (\Throwable $e) {
            Log::error('Archiving announcements to Google Drive failed', [
                'file' => $historyFilename,
                'exception' => $e,
            ]);

            return false;
        } finally {
            if (is_resource($stream)) {
                fclose($stream);
            }
        }

        $local->delete($this->currentFile);

        return true;
    }

    private function archiveFailed()
    {
        return redirect()->back()->withErrors([
            'archive' => 'Nie udało się zarchiwizować obecnych ogłoszeń na Google Drive. Ogłoszenia nie zostały zmienione, spróbuj ponownie później.',
        ]);
    }

    public function show($filename)
    {
        // Only allow specific filenames
        if (!in_array($filename, [$this->currentFile, $this->nextFile])) {
            abort(404);
        }

        if (!Storage::disk($this->disk)->exists($filename)) {
            abort(404);
        }

        return response()->file(
            Storage::disk($this->disk)->path($filename),
            [
                'Content-Type' => 'application/pdf',
                'Cache-Control' => 'no-cache, no-store, must-revalidate, max-age=0',
                'Pragma' => 'no-cache',
                'Expires' => '0'
            ]
        );
    }

    public function updateCustomButton(Request $request)
    {
        $validated = $request->validate([
            'enabled' => 'required|boolean',
            'name' => 'required|string|max:255',
            'url' => 'required|string|max:500',
        ]);

        $settings = CustomButtonSetting::getSettings();
        $settings->update($validated);

        return redirect()->back()->with('success', 'Custom button settings updated successfully!');
    }
}
