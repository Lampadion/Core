# Набросок файлов релиза

```text
└── dist/
    └── @0.0.0/ # Version tag and folder
        ├── <platform’s binary file (PBF)> # Windows, Linux, macOS, Android files
        ├── <PBF’s .sig file>
        ├── checksums
        ├── checksums.sig
        ├── README.md # Release notes
        └── manifest.json
```

## manifest.json

```json
{
  "name": "Lampadion",
  "version": "0.0.0",
  "release_date": "2026-12-11",
  "artifacts": [
    {
      "name": "lampadion-windows-x86_64.exe",
      "platform": "windows",
      "architecture": "x86_64",
      "format": "executable",
      "sha256": "..."
    }
  ]
}
```
