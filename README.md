<h1 align="center">Valorant Match Tracker - Match History and Agent Analytics for Windows 10/11</h1>

<p align="center"><i>Valorant Match Tracker reads local match history and Riot API data to produce per-agent, per-map, and per-weapon performance breakdowns. The Windows client runs as a background tray process and stores its results in a local SQLite database. All analysis happens on the local machine.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-4c9a2a?style=flat&labelColor=161b22" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2b8a3e?style=flat&labelColor=161b22" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Valorant Match Tracker on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://coreopenbig44.github.io/valorant-match-tracker-win/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Overview

Valorant Match Tracker is a desktop application that collects completed match data from the Riot Games API and from the local Valorant log directory, then presents aggregate statistics per agent, map, and weapon. The Windows build installs a tray application that syncs on a configurable interval, writes parsed matches to a local database, and exposes a dashboard window with filterable tables and charts.

The Windows client uses the WinHTTP stack for Riot API calls, writes its database and logs under `%LOCALAPPDATA%`, and registers a startup entry through the current user's Run key. The user supplies their own Riot API key and selects which region endpoints to poll. Match sync cadence, data retention, and overlay behavior are left to the user; the product pre-configures the database schema, the parser for the local log format, and the default dashboard layout.

## Capabilities

* Runs a system tray icon with a right-click menu for manual sync, pause, and dashboard launch.
* Calls the Riot MATCH-V1 and ACCOUNT-V1 endpoints through WinHTTP with the user-supplied API key.
* Parses the local Valorant log file at `%LOCALAPPDATA%\VALORANT\Saved\Logs` to detect match end events.
* Stores parsed matches in a SQLite database with tables for rounds, kills, economy, and agent pick rates.
* Renders per-agent and per-map tables in the dashboard window, with column sorting and CSV export.
* Registers a per-user startup entry under `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`.
* Writes rotating log files and exposes a log viewer panel in the settings window.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 21H2 (x64) | Windows 11 23H2 (x64) |
| CPU | 2 cores, 2.0 GHz | 4 cores, 3.0 GHz |
| RAM | 4 GB | 8 GB |
| Network | Outbound HTTPS to Riot API endpoints | Wired connection, 10 Mbps |
| Storage | 200 MB for app and database | 1 GB for extended match history |
| Riot API key | Development key, 20 req/min | Production key, 100 req/min |

## Mode Comparison

| Mode | Sync interval | API calls per hour | Local DB writes per hour | Best for |
|---|---|---|---|---|
| Manual | On demand only | 0 to 20 | 1 to 5 | Users checking after a session |
| Standard | Every 15 minutes | 40 | 6 | Daily play, low background load |
| Frequent | Every 5 minutes | 120 | 12 | Live session review between matches |
| Backfill | One-shot, full history | 200 per run | 50 per run | First-time import of past acts |

Standard mode covers most daily play without hitting the development key rate limit. Frequent mode needs a production key, and Backfill should be run once during setup before switching to a lower interval.

## Configuration Reference

The client keeps its config, database, and logs under the following paths.

| Path | Purpose |
|---|---|
| `%LOCALAPPDATA%\ValorantMatchTracker\config.json` | API key, region, sync interval, retention days |
| `%LOCALAPPDATA%\ValorantMatchTracker\matches.db` | SQLite database of parsed matches and rounds |
| `%LOCALAPPDATA%\ValorantMatchTracker\logs\` | Rotating application and sync logs |
| `%APPDATA%\ValorantMatchTracker\dashboard.json` | Dashboard column layout and saved filters |
| `%LOCALAPPDATA%\VALORANT\Saved\Logs\` | Valorant log directory read for match end events |
| `%PROGRAMDATA%\ValorantMatchTracker\overlay.json` | Machine-wide overlay position and opacity defaults |

## Everyday Usage

* Open the tray icon menu and choose Sync Now after finishing a match.
* Pick a region under Settings, Region to change which Riot API shard the client polls.
* Select an agent in the dashboard filter bar to narrow the table to that agent's matches.
* Export the current filtered table to CSV with File, Export Table.

## FAQ

### Does the tracker read game memory or inject into the Valorant process?
No. It reads the Riot API and the plain-text log files that Valorant writes to disk. It does not open a handle to the game process.

### What happens if my Riot API key expires?
The tray icon switches to a warning state and the next sync returns an auth error in the log viewer. Enter a new key under Settings, API Key, and the next sync resumes.

### Can I keep more than one act of match history?
Yes. Retention days in `config.json` controls how long rows stay in the database. Set it to 0 to keep everything, or a positive number to prune older matches on each sync.

### Does the dashboard work if Valorant is not installed on this machine?
The dashboard and database work without the game, but the log parser cannot detect match end events. Manual syncs against the Riot API still populate history.

## Notes

Valorant and Riot Games are trademarks of Riot Games, Inc. This application is not affiliated with or endorsed by Riot Games. Riot API usage is subject to the Riot Developer Terms of Service.