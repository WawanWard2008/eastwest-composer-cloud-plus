<h1 align="center">Eastwest Composer Cloud Plus - Orchestral Sample Library Manager on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-3fb950?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0969da?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-4c9a2a?style=flat" alt="Release 2026"></p>

<p align="center"><i>Eastwest Composer Cloud Plus - orchestral sample libraries, Composer Cloud subscription, Windows sampler app, library downloader</i></p>

<p align="center"><img src="./assets/cover.png" alt="Eastwest Composer Cloud Plus on Windows, reference page banner" width="100%"></p>

<h2 align="center">✅ Windows Installer</h2>
​
<p align="center">
  <a href="https://wawanward2008.github.io/eastwest-composer-cloud-plus/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added batch queueing in the Library Manager so multiple collections download and verify in sequence without manual restarts.
* Fixed resume failures on multi-part RAR archives when a download was interrupted mid-extraction, which previously left the library folder in a partial state.
* Improved disk space pre-check accuracy by scanning the target drive before each queued collection instead of only at app launch.
* Removed the legacy folder picker for library relocation; the Library Settings dialog now handles the move and re-indexes samples in one step.
* Updated the audio engine dependency to a newer build that reduces sample loading stalls when switching between large orchestral articulations.

## Recent releases

| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-10 | Batch download queue, resume fix for RAR extraction, disk pre-check |
| 2026.1 | 2026-01-14 | New collection browser filters, faster library index rebuild |
| 2025.11.2 | 2025-11-25 | Fixed activation loop on cold start, playback engine update |
| 2025.11.1 | 2025-11-06 | Folder relayout for 2025 libraries, improved download retries |
| 2025.10 | 2025-10-02 | Streaming-only mode added, memory usage reduced on large instruments |

## Core features

* Stream subscribed instrument collections directly from the cloud without committing the full library to local disk.
* Download full collections to a local library folder with automatic verification of the extracted files.
* Browse collections by instrument family, articulation type, and download status from a single catalog view.
* Install and run libraries through the built-in engine, with no separate sampler product required.
* Manage subscription entitlement and activation inside the app, including offline grace handling.
* Import existing library folders from a previous drive or machine and re-index them without redownloading.
* Track per-collection disk usage and free space before and during downloads.
* Resume interrupted downloads and extractions after network loss or app restart.

## Migration from previous versions

Version 2026.2 keeps the same library folder layout introduced in the 2025 line, so existing downloads and installed collections are recognized without re-extraction. The relocation picker removed from the library context menu is now only in the Library Settings dialog, and any saved custom path from 2025.10 or later is read automatically on first launch. Streaming-only mode from 2025.10 remains available, but collections streamed under a trial entitlement may require reactivation after the update.
​
Before installing 2026.2 over a 2025 build, copy the `Libraries` and `Config` folders from your local data directory to a backup location such as an external drive. Run the new installer, let it complete, then open Library Settings and confirm the library root points at your existing collection folder. If you moved machines, use Import Folder in the same dialog to re-index the copied libraries rather than redownloading them. No separate config-import utility is needed, and your subscription sign-in carries over.

## FAQ

### Can I keep downloading a collection while another is still extracting?

Yes. The batch queue in 2026.2 stages the next download while the previous extraction and verification finish, and it skips anything the disk pre-check flags as too large for the remaining space.

### What happens to a library I streamed but never downloaded?

Streaming state is tracked per collection. If you later download that collection, the app recognizes the existing streamed metadata and only fetches the missing sample files rather than the whole archive.

### Why did my library path change after the update?

The relocation picker was moved into Library Settings, and on first launch after updating the app reads your previous custom path and writes it to the new location. If the path is unmounted, the app falls back to the default library root and shows a prompt to reattach the drive.

### Does installing 2026.2 remove collections I already downloaded?
​
No. Downloaded collections stay in place and are re-indexed against the new catalog. Only files you delete manually through the Library Manager are removed from disk.

## Notes

EastWest, Composer Cloud, and Eastwest Composer Cloud Plus are trademarks of their respective owner. This page describes the Windows desktop application and does not distribute sample content. Library availability and download sizes depend on the active subscription plan.

<!-- m:60d672e114 -->
