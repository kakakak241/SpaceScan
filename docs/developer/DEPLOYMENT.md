# Deployment — SpaceScan

## Build artifacts

After `npm run tauri build`:

| Artifact | Path |
|---|---|
| Portable EXE | `target/release/spacescan.exe` |
| NSIS installer | `target/release/bundle/nsis/SpaceScan_*_setup.exe` |
| MSI | `target/release/bundle/msi/SpaceScan_*_en-US.msi` |

## Code signing (recommended for public release)

1. Purchase Authenticode OV certificate (DigiCert, Sectigo, etc.)
2. Sign EXE and installer:

```powershell
signtool sign /fd SHA256 /a /tr http://timestamp.digicert.com /td SHA256 `
  target\release\spacescan.exe
```

3. Re-sign bundled NSIS/MSI outputs similarly.

## GitHub Releases

1. Tag `v0.1.0-rc.1`
2. Upload NSIS + MSI + portable zip
3. Include `LICENSE` and checksums

## winget (post-signing)

Publish manifest to `winget-pkgs` with signed installer URL.

## Privacy

No telemetry endpoints. Optional updater disabled until signing configured.
