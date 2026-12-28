# Microsoft Store

**Not registered.** This browser has no place in the Store: the identity in `AppxManifest.xml` is a placeholder, so a package made here is only for trying it on your own computer.

The Store signs the package after the certification, so nothing here needs a certificate.

## Build the package

On Windows, with the Windows SDK:

```powershell
packaging\windows\make_msix.ps1            # compiles with --features store, writes dist\*-store.msix
packaging\windows\make_msix.ps1 -Unpacked  # also leaves a folder to try before sending
```

Or run the **Microsoft Store package** workflow on GitHub and download `store-msix-x64`.

To try it, turn on Developer Mode in Windows, run the `Add-AppxPackage -Register` command that the script prints, and remove it later in Settings > Installed apps. Check at least:

- Settings > About says that the Store manages the updates.
- Windows offers the browser in Settings > Default apps, and a link from another program opens in it.
- "Start with Windows" turns on and off, also from the Task Manager.
- The profile is in `%LOCALAPPDATA%\Packages\Kneko.StorePlaceholder_*\LocalState`.

The Windows App Certification Kit (part of the SDK) runs the technical checks of the Store beforehand.

## Partner Center

| Field | Value |
| --- | --- |
| Package/Identity/Name | `Kneko.StorePlaceholder` (**placeholder**) |
| Package/Identity/Publisher | `CN=Kneko-StorePlaceholder` (**placeholder**) |
| PublisherDisplayName | `Kneko Project` (**placeholder**) |
| Website | none yet |
| Privacy policy | none yet: **must be online before sending** |

Partner Center asks why the package needs `runFullTrust`. An answer that fits:

> Kneko is a classic Win32 desktop web browser written in Rust. It needs runFullTrust to run as a desktop program: it hosts the Microsoft Edge WebView2 Runtime in its own window and saves downloads in the folder that the person chooses.
