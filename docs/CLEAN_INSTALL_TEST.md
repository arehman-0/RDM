# Clean-install test plan (Windows 10/11, fresh VM)

1. Run `scripts/smoke-test.ps1 -Installer release\IDM-Replica-<version>-x64-lite-setup.exe` (automated install, run, uninstall).
2. Manual: install LITE with no WebView2 present; confirm the bootstrapper installs it.
3. First run: components download and SHA-256 verify; a YouTube URL downloads and muxes.
4. Extension: Manual install (developer mode) -> Connect -> Allow in app -> send a download.
5. Tray: close window keeps app running; Quit stops active downloads safely.
6. Repeat with the FULL installer offline.
7. Uninstall: program, shortcuts, "Start with Windows" entry removed; downloads kept; optional data removal works.
