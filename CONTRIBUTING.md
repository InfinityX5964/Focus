# Contributing

Thanks for considering a contribution to Focus.

## Before you start

- Search existing issues before opening a duplicate.
- For larger changes, open an issue first to discuss the proposed behavior.
- Keep the existing visual language and avoid unrelated redesigns.
- Preserve the Tauri identifier (`com.infinityx.pomodoro`) unless a deliberate migration is planned.

## Development setup

1. Install Node.js LTS, Rust via `rustup`, and the Windows MSVC C++ build tools.
2. Run `npm install`.
3. Run `npm run dev` to launch the desktop app.
4. Run `npm run check` before submitting changes.
5. Run `npm run build` to verify the native release build on Windows.

## Pull requests

- Explain the problem and the change.
- Include screenshots or a short recording for visual changes.
- List the manual tests performed, especially for timer progression, persistence, audio, and floating-window behavior.
- Keep changes focused and update documentation when behavior or setup changes.
- Do not commit build output, local settings, or personal data.

## Architecture notes

The current frontend is intentionally self-contained in `src/index.html`. The Rust/Tauri shell lives in `src-tauri/`. The app uses local storage keys prefixed with `pomo.`; changing or removing these keys can break compatibility with existing user data.
