# LUMEN

LUMEN is a new, standalone cinematic streaming application. The first development target is Android.

## Current phase

- Android app in Rust using Dioxus Mobile.
- Mobile-first dark interface based on the supplied LUMEN design references.
- Local demo catalogue and navigation are included as UI scaffolding.
- Authentication, playback, remote catalogue and user data are not connected yet.

## Build locally

Install Rust, Android Studio / Android SDK, Android NDK, and Dioxus CLI:

```bash
cargo install dioxus-cli --version 0.7.0
```

Then build the Android app:

```bash
dx build --platform android --release
```

## Project principles

1. Build and validate Android first.
2. Keep the application independent from all other projects.
3. Do not connect Vercel or Supabase during the initial Android UI phase.
4. Add server-backed authentication, catalogue, profiles, favourites and playback progress in a later phase.

## Current status

Version: `0.1.0` — initial Android interface scaffold.
