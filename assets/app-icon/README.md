# App icons

Every icon renders from the SnipeCAD master (`SNIPEcad-icon.png`,
`logo-assets-export/Craft`); the SVG slots are vector traces of the raster
master. The upstream generated icon no longer ships.


The stable icon is `snipecad-1024.png` (the padded master). The packaging scripts derive the other
sizes from it:

| File | Where it goes |
|---|---|
| `snipecad.ico` | `snipecad.exe` resources and the MSI shortcuts (Windows) |
| `snipecad.icns` | `SnipeCAD.app/Contents/Resources` (macOS) |
| `snipecad-256.png` | the window and About icon on Linux, and the AppImage/menu entry |
| `hicolor/<size>/apps/com.snipebrowser.snipecad.png` | the freedesktop icon theme, so docks and menus find the app by its id |

## Nightly

The Nightly channel has its own icon, so a nightly window, taskbar button and bundle are not
mistaken for the stable app. It is the same mark — foreground unchanged, no badge — on a deeper
background, derived from the stable 1024 master (never an upscale):

| File | Where it goes |
|---|---|
| `snipecad-nightly-1024.png` | the master the `.icns` is generated from |
| `snipecad-nightly.png` | the Linux nightly tar (`snipecad-nightly.png` beside the executable) |
| `snipecad-nightly.ico` | `snipecad.exe` of a nightly build (`build.rs`) |
| `snipecad-nightly.icns` | `SnipeCAD Nightly.app/Contents/Resources`, `CFBundleIconFile snipecad-nightly` |

`nightly-provenance.json` records the exact transform (which pixels changed, and from which
colour), so the nightly icon can be regenerated or reviewed against the stable one. Regenerating
either set is a deliberate change: check the result at 16 px before replacing a file.
