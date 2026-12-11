# Code signing

The installers are **not signed yet**, so Windows SmartScreen warns on first run.
Until they are, publish `SHA256SUMS.txt` next to every installer and tell users to verify it.

## Plan
1. Obtain a code-signing certificate (OV, or EV for immediate SmartScreen reputation).
2. Sign the app exe and the NSIS installer with `signtool sign /fd SHA256 /tr <timestamp-url> /td SHA256`.
3. Add the certificate as a CI secret; sign in `scripts/build-installer.ps1` before computing `SHA256SUMS.txt`.
4. Never commit certificates or passwords.
