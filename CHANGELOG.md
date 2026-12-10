# Changelog

## 1.3.16 - 2026-12-10

### New look

- Redesign the dialogs, cards, buttons, tabs, menus and text fields in one shared style, with neutral grays instead of a blue tint in the dark theme.
- Show artwork for each Unreal Engine version on the engine cards, taken from the Epic Games Launcher if it is installed on your PC and from our own set otherwise. The buttons sit at the bottom of the card, and **Plugins** shows how many updates are available.
- Mark the default engine with a blue line under its card. Turn it off with **Show default engine border** in **Settings**.
- Put the title, search and filters of Projects, Library and Storage in one bar at the top of the page.
- Brighten cards slightly on hover instead of drawing an outline.
- Center the message on a page that has nothing to show.

### Engines and plugins

- Show the engine options as a searchable list with a description and size for each module. The sizes are read ahead of time, so the list opens without waiting.
- Show the progress of a running installation, update, verification or removal on the engine card. An installation can be stopped and resumed from its card.
- Show the plugins of an engine as cards with their installed version, available version and update status.

### Library and projects

- Rename project categories. Projects in the category move along with the new name.
- Manage library folders and project categories in the same kind of dialog, with rename and delete buttons on each row.
- Show or hide hidden Library items with the eye button next to the search field.

### Fixes

- The Library folder list grows when you add folders, instead of staying small and scrolling.
- Text is vertically centered in every text field, and all fields have the same size.
- Disabled buttons are readable in the light theme.

## 1.3.15 - 2026-11-26

### Fab downloads

- Install a plugin saved with **Download only** from the saved copy instead of downloading it again. Each file is verified while it is copied, and only missing or damaged files are downloaded.
- Delete the downloaded chunks once a package is installed, a plugin is saved or a project is created, so a package no longer takes its space twice. When a plugin is installed into several engines of the same version, the chunks are kept until the last engine.
- Add **Retry** to failed and stopped Fab Library transfers in **Downloads**: plugin installs, **Add to project**, project creation and plugin **Download only**. Retry uses the same choices, and a plugin install retries only the engine of that row.
- Show progress as **Downloaded: X of Y compressed** and **Written to disk: X of Y unpacked**. Re-checking a saved plugin shows **Checked: X of Y**, since nothing is downloaded or written.
- Hide **Stop transfer** while downloaded chunks are being removed, as the transfer is already complete.

### Messages

- Say how much space is needed, how much is free and on which folder when there is not enough disk space.
- Name the program running from an engine when an engine change needs it closed.

## 1.3.14 - 2026-11-22

### Faster Fab downloads

- Download Fab content many chunks at a time. **Add to project** for asset packs and plugin **Download only** used to fetch one chunk at a time.
- Scale simultaneous downloads to the connection, as Epic's own downloader does: start at 16 and go up to 100 while speed keeps up. Back off when speed drops or the CDN starts failing requests. This applies to asset packs, plugins, project templates and plugin updates.
- Write and verify several files at once, so packs with many small files no longer wait on one file at a time.
- Keep the **Network received** counter moving while files wait on the network.
- **Stop transfer** and failed files now cancel downloads still in progress straight away, and show the failed file's own error.

### Storage

- Rename **Vault Cache** to **Storage**, with **Vault Cache** and **Backups** tabs. **Backups** shows the plugin backups and space used for each engine, with **Manage backups** to keep, restore or delete them.
- Remove the working files of a plugin update that was cut off, at startup and before the next update. Saved plugin backups are never touched.

## 1.3.13 - 2026-11-20

- Add engine components faster. Adding a content pack or platform from **Engine options** now checks and downloads only the files that component adds, instead of first hashing the whole installed engine. A full check of every engine file remains under **Verify**.
- Show what a component change is doing: **Checking added engine components**, then **Downloading N component files**. It no longer reports new component files as missing or corrupted.
- Add **Retry** to failed and stopped engine component changes and engine verifications in **Downloads**. It runs the same operation again, with the same component selection, without reopening the engine.
- Explain why a Fab plugin package was refused. The message now says whether the package has no plugin descriptor or several, lists their paths, and names the artifact, its build and the requested engine version.

## 1.3.12 - 2026-11-20

- Update Unreal Engine previews in their existing folder. The launcher compares exact builds, so **5.9.0 Preview 1** can update to **Preview 2** even though both report the same version.
- Offer **Update** on the installed engine card and in Engine versions, with **Update preview** in the Workspace banner. The update preserves selected engine components and installed Marketplace plugins.
- Check local engine files in parallel during updates. Reuse each matching file after one staging hash and verify the complete staged engine before replacement.
- Name every preview as Epic names it, so **Preview 3** and later previews show correctly without a launcher update. An installed preview keeps its name after Epic publishes the next one, and **Update** takes it to the next preview or to the final release in the same folder.
- Show each engine update step in Downloads and in the status bar, such as **Step 4 of 8 · Final verification of updated engine files**. Each bar measures its own step in bytes or files. The last file checks run faster.
- Stop an update when the Epic Games Launcher is installing or updating the same engine, and say so. An update that Epic's launcher overtakes no longer reports a custom-file conflict.
- Recover an engine that the Epic Games Launcher updated: **Verify** and later updates read the build now in the folder.
- Hide **Stop transfer** once a verified update is being applied, and remove unused files left by an earlier update of the same engine.
- Fix stretched text in the Downloads activity details.
- Keep loaders and progress moving smoothly during engine transfers. The Downloads page no longer waits on the busy install drive, and the window no longer pauses between frames while a transfer runs.
- Open the engine install dialog and start an install without freezing the window.
- Retry a failed Epic Games Launcher registration when you **Verify** the engine, so Unreal tools can find it.

## 1.3.10 - 2026-11-19

### Plugin updates

- Fetch up to eight missing chunks at once and reuse installed files that match the new build. Verify files before replacing the plugin and keep the previous version available for rollback.
- Stop a plugin update from Downloads or Engine plugins while the launcher downloads, prepares, or backs up files. Retain downloaded chunks for retry.

### Engine previews

- Compare exact build IDs so a new preview appears even when it shares the installed preview's version number.
- Show **5.9.0 Preview 1** and **5.9.0 Preview 2** by name. Install different previews in separate folders and remember banner dismissal for each build.
- Mark separate custom installations that share a version, and show the installation folder when hovering over the engine version.

## 1.3.9 - 2026-11-16

- Refresh engine version labels for known projects when their `.uproject` files change, even with startup project scanning turned off.
- Read the current engine association before opening a project so the launcher selects the correct Unreal Editor.

## 1.3.8 - 2026-11-13

- Refresh the engine builds Epic returns when some catalog branches lack build details. Show the missing coverage and preserve hotfix history across partial checks.
- Label the installed Unreal Engine 5.9 MegaJam build **5.9.0 Preview** on its Workspace card.
- Fix dialogs shifting sideways at fractional display scaling, including **Add to project**.

## 1.3.7 - 2026-11-10

### Engine previews

- Identify preview releases from Epic's catalog and label them in the engine list and version picker.
- Show an available preview in a dismissible gold Workspace banner. Remember dismissal and keep a compact notice beside the engine storage total.
- Use either preview install control to add or reveal an install card with that release selected. Bring the card into view and reuse it on repeat clicks.
- Move the cloud storage badge closer to the Engine versions heading. Open Unreal Engine announcements from **Release notes**.

### Projects and downloads

- Fill the Create project destination from the last used folder, Epic Launcher's configured project location, or the default Unreal Projects folder.
- Download project template chunks concurrently with bounded memory use, retain file hash verification, and respond to Stop during chunk downloads.
- Wait for the pointer to pause before showing project-card path tooltips and dialog close help, reducing flashing while moving across the project picker.

## 1.3.6 - 2026-11-08

### Projects

- Add **Open project** above **Hide project** in project menus.

### Library and downloads

- Queue asset imports and new projects alongside plugin installs. Keep adding items while a transfer runs, and remove waiting jobs from **Downloads**.
- Ask before replacing existing project files with the original Fab files. Restore the previous files if applying the replacement fails, and keep recovery copies if Windows blocks restoration.
- Show failed Library installations in red. Align the smaller download icon and spinner with the **Transfer activity** title, and use a black spinner on the highlighted **Downloads** button.

## 1.3.5 - 2026-11-02

### App icon

- Replace the crown app icon with the new gold-and-black launcher artwork across the app window, taskbar, tray, desktop/Start menu shortcuts and installer.
- Include Windows icon sizes from 16 to 256 pixels for small icons and larger desktop views. Keep the original 400-pixel PNG for the app window.

## 1.3.4 - 2026-10-27

### Library

- Show all owned code plugins in the Library, including Quixel Bridge and legacy Marketplace plugins without a public Fab listing URL.
- Remove product-specific visibility exceptions. Plugin visibility no longer depends on a particular catalog ID, publisher namespace or public listing link.

### Known limitations

- Installation and Download only still require an available package compatible with the selected Unreal Engine version. A visible owned plugin may not have a public listing or update date.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.3.3 - 2026-10-27

### Plugin packages

- Skip non-Windows binaries and platform-specific Intermediate build files when installing, updating or using **Download only**. Apply the same file selection to all three operations.
- Keep Windows precompiled manifests and object files required for packaging games, along with source code, content, configuration, shaders and resources.
- Keep older full-platform cache downloads verifiable. Give filtered downloads their own file-based identity and expected-file records so omitted platforms are not reported as missing or damaged.
- Display release versions without SemVer build metadata, such as **0.79.3** for a package labelled `0.79.3+0.1`. Preserve the original descriptor and complete package label for verification and detailed information. Build metadata alone does not become a higher release version.

### Download progress

- Keep byte totals visible when advancing between files, fixing the flickering downloaded/prepared information and jumping activity panel.
- Show **Network received**, **Package download size** and **Files prepared** separately, using readable binary units. A compressed package download can expand to a much larger set of files; cached chunks can also reduce the amount received over the network.
- Label file preparation progress explicitly rather than presenting it as the percentage downloaded from the network. Use the same size presentation for Download only.

### Known limitations

- Precompiled files for other target platforms are omitted. Building for another platform may require rebuilding the plugin from publisher-supplied source or obtaining a separate package.
- Existing installed files and older standalone cache downloads are not automatically pruned or refreshed. An engine plugin and a Download only cache copy can contain different versions.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.3.2 - 2026-10-23

### Startup and preferences

- Remember the last open page by default, including the Projects tab, Pinned/category selection, search, engine filter and grid/list view. Choose a fixed startup page in Settings if preferred.
- Remember Library sorting, including **Latest added** and **Latest update**, and Projects sorting, including **Recently opened**, independently of the chosen startup page.
- Add large **Discord support** and **GitHub repository** buttons beside the Epic account section in Settings.

### Library and Vault Cache

- Detect `.uproject` files in package manifests for all **ASSET_PACK** items. Complete project packages automatically use **Create project**; prevent importing those packages into an existing project.
- Add multiple Vault Cache locations in Download settings, choose a default, and optionally ask which configured location to use for each download. Browse all cache locations together or filter to one location.
- Reuse valid shared download chunks across configured cache locations.
- Add read-only cache verification with **Healthy**, **Needs redownload**, **Not verified** and **Metadata only** results. Verify manually from Settings, Vault Cache menus, or a Library item's right-click menu, including its type icon.
- Keep verification manual by default. An optional Settings switch enables a startup check at most once a day. Verification runs without a speed cap, continues while browsing, and waits during downloads and file operations.
- Show current files, byte/file progress, results, Details and Stop controls while verification runs. Retain each item's result independently so downloading another asset does not clear unrelated health results.
- Check older plugin downloads against their exact original package manifest when available. Keep metadata-only listing folders separate from downloaded payloads.

### Known limitations

- Package classification and recovery of missing verification metadata depend on Epic's available package manifests and your account access. Items without trusted file hashes remain **Not verified**.
- Verification checks cached downloads, not installed engines, plugins or project copies. It reports damage; it does not repair or redownload payloads automatically.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.3.1 - 2026-10-23

### Limited-Time Free

- Add a **Limited-Time Free** page showing Fab's current offers, end dates, countdowns and library ownership. Open an offer on Fab to claim it.
- Refresh offers automatically, with manual refresh and clear notices when saved information needs checking. Group the offer information and deadline in a blue-outlined panel matching Downloads.
- Place the sidebar button directly above the divider over Documentation. Hide the countdown or turn off the sidebar button in Settings; the button is enabled by default.

### Vault Cache

- Add a **Vault Cache** page using the cache location selected in Download settings, with total size, per-item sizes, search and sorting.
- Match cached items to library artwork and titles where possible. Keep actions in right-click and three-dot menus, including opening folders, viewing matched library items and removing cached data with confirmation.
- Hide internal database files from item cards. Explain shared download chunks and when they can be removed; removing cached data does not uninstall engines, plugins or projects.
- Add a Settings toggle for the Vault Cache sidebar button, enabled by default.

### Interface

- Align shared button and dropdown labels, icons and search fields consistently, including at fractional Windows display scaling.
- Match Library folder controls and **Show hidden** text to the compact control style.
- Use one small circular loader throughout the launcher, white in dark theme and dark in light theme. Add a build check to prevent separate loader implementations.

### Known limitations

- Fab offers must be claimed on Fab. Availability and ownership information depend on Fab's services; saved offers are marked when they need checking.
- Some cached items cannot be matched to a library listing. Cache removal may require downloading the data again; wait for downloads in both launchers to finish before clearing it.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.3.0 - 2026-10-21

### Plugin downloads

- Add **Download only** inside **Install to engine**, with a UE version picker and a choice of the plugin cache or a custom folder. No installed engine is required.
- Save the latest eligible Windows plugin package for the selected UE version in a separate build folder, including source code when supplied by the publisher. Verify downloaded files and reuse unchanged saved packages without overwriting modified copies.
- Show download progress, file verification counts, cancellation, and **Open plugin folder** on Downloads. Download-only packages do not register as installed plugins or clear engine/plugin update notices.

### Project backups

- Add **Backup project** to project right-click and three-dot menus. Choose a destination and use **Make Backup** to save a full copy in a new timestamped folder.
- Show copied bytes, file progress, cancellation, and **Open backup folder**. Backups continue when the dialog is closed; click the footer progress to reopen it.
- Preserve the original project and publish the backup only after copying completes. Reject linked folders, nested destinations, and existing backup folders; detect changes to source files during the copy.
- Wait for active backups before applying a launcher update or switching builds.

### Interface

- Lower floating page actions to leave space below the window controls, keeping page titles and subtitles left-aligned. Long subtitles truncate before the actions and remain available on hover.

### Known limitations

- Source engine builds may need to rebuild downloaded plugins. Source code is included only when supplied by the publisher; binary-only plugins are not guaranteed to work with custom engine builds.
- Close the project in Unreal Editor before backing it up. Project backups are full copies, not incremental snapshots.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.2.9 - 2026-10-21

### Library

- Fix **Latest added** sorting for recent Fab acquisitions by reading acquisition dates from the Fab library, with legacy Epic entitlement dates as a fallback.
- Preserve cached dates if a refresh fails and show a useful retry message. Items without a recorded acquisition date remain last.

### Project discovery

- Show skipped folder paths and reasons in scan results, including inaccessible folders and folder links. Keep the latest results available in Downloads and through Settings.
- Add **Scan project folders on startup**, off by default. Existing saved choices are preserved; manual refresh and **Rescan folders** remain available.
- Add **Show scan-completion notifications** so scan popups can be disabled independently. Click a scan notification to open its results.

### Interface

- Keep page actions floating at the top right, independent of the page title, so resizing does not push the title or split the action group into separate rows.
- Move **Engine versions** from the sidebar to the top right of Settings, retaining its engine update indicator.

### Known limitations

- Some library items may still lack an acquisition date; **Latest added** reports date coverage.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.2.8 - 2026-10-21

### Library and plugin checks

- Improve matching of owned plugins when their Fab listing link is missing or stale. Verify candidate packages using listing identity or publisher, name and module metadata; keep engine compatibility and ambiguity checks.
- Distinguish an unresolved plugin match from a failed update request, with more useful status details.
- Add **Latest added** sorting using Epic entitlement acquisition dates, newest first. Show date coverage and place items without a recorded date last.
- Show Library card information, hide and folder icons on hover or keyboard focus. Keep folder controls visible while their menu is open.
- Remove the redundant **All categories** dropdown; use the existing category buttons to filter the Library.

### Workspace and preferences

- Show all engine cards in wrapping rows instead of hiding additional engines behind **More engines**.
- Drag engine cards to rearrange them, including between rows. Remember the order across restarts without changing the default engine.
- Sort the project engine-version filter numerically, newest first, with **All versions** at the top.
- Add a space to the main launch label, such as **Launch UE 5.8.4**.
- Add **Close to system tray** in Settings. Turn it off to quit the installed launcher when pressing X; Windows startup behavior remains separately configurable. Portable builds continue to exit on X.

### Known limitations

- Epic does not provide usable acquisition dates for every library item. **Latest added** orders items with available dates first and reports coverage.
- Plugin matching still requires a unique, verified owned package. Unresolved identity or incompatible builds cannot be updated automatically.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.2.7 - 2026-10-20

### Engine updates

- Replace **Launch** with a gold-orange **Update** button when an engine hotfix is available. Start the update directly, keeping the installation path, selected components, plugins and custom files.
- Verify the staged update before replacing engine files, and restore the original installation if activation fails.
- Show verification, registration and cleanup progress instead of leaving Downloads at 100% while work continues.
- Clear the engine update indicator when the release is installed. Show the newest usable launcher-managed hotfix per engine branch so an older copy does not reappear as a separate card; retain distinct custom/source builds.

### Plugin rollback

- Save the current plugin before updating it. Open **Manage plugins → Plugin backups** to restore a saved version, keep it, or delete its backup.
- Keep new backups for seven days by default, with settings for 14 days, 30 days or manual deletion only. **Keep** protects an individual backup from expiry. Expired backups are cleaned up when opening the backup manager or updating plugins for that engine.
- Verify backup contents before restoring to the same engine installation. Save the replaced plugin as another backup so a restore can be undone.
- Restore captured Epic registration when a matching record is available, and report when registration could not be restored.

### Interface

- Dim entire plugin rows while checks are running, including icons, text, status and actions.
- Fix **Manage plugins** hover contrast in the light theme.
- Move **Find projects** to the top toolbar in place of **Scan a folder**, removing the duplicate beside project categories.

### Known limitations

- Plugin backups begin with the next update; previously deleted versions cannot be recovered. Rollback applies to plugins only.
- Older engine copies remain on disk when consolidated into one card.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.2.6 - 2026-10-20

- Show available engine hotfixes on Workspace cards with a warning border and the target version, such as **Update available - UE5.8.4**. Click the status to view engine releases.
- Add the same circled exclamation indicator to **Engine versions** in the sidebar when an installed engine has an update available.
- Use consistent gold-orange warning colors for engine updates, **Manage plugins**, and Library update cards and buttons.
- Rename the selected engine badge to **Default** so it is distinct from update status.
- Remember the window position alongside its size and maximized state across cold starts. Preserve the normal position while minimized or in the tray, and keep the window on-screen if a monitor is disconnected.

## 1.2.5 - 2026-10-19

- Start in the system tray by default when Windows startup is enabled, without a taskbar button. Add a separate **Start in system tray** setting and update the installer option; turn it off to show the window at sign-in.
- Refresh project thumbnails automatically when their screenshot changes. Read and decode images in the background, retry incomplete writes, and preserve custom project artwork priority.

## 1.2.4 - 2026-10-18

### Plugin installation and downloads

- Select multiple engines in **Install to engine**. Resolve the latest eligible compatible plugin package independently for each engine, respecting the Fab library build setting and preserving existing installations.
- Queue additional plugins while another installation is running. Show waiting jobs in Downloads with **Remove** and **Clear waiting list**, and prevent duplicate plugin/engine targets.
- Restore **Stop transfer** for Library installations. Stop the current job and its remaining engines, clean up partial files, and retain completed installations. Other queued jobs continue.
- Record per-engine installation outcomes and recover the waiting queue if an installation worker stops unexpectedly. Keep launcher updates and account changes protected while installation jobs are pending.

### Plugin updates and interface

- Check plugin updates automatically after startup/sign-in without opening Library. Show an orange **Manage plugins** link and circled exclamation on each engine with an available update.
- Enable **Wait for builds listed in the Fab library** by default for new settings and older settings without a saved choice. Preserve explicitly saved choices. This checks library availability, not publisher approval.
- Show engine installation status immediately after the local executable check, without waiting for plugin counting and project history.
- Use gold Download, yellow-green Read and green Write graphs, and restore the blue download icon on engine installation activity.
- Replace the single-engine dropdown with readable multi-engine selection rows.

### Known limitations

- Waiting plugin jobs are kept for the current session only and are not restored after exiting the launcher.
- Windows 10/11 x64 only. Installer and portable builds remain unsigned.

## 1.2.3 - 2026-10-18

### Library organization

- Organize Fab Library items into folders with create, rename, move and delete controls. Organization is saved locally for each Epic account without moving installed files.
- Hide or restore items with the eye icon. **Show hidden** displays only hidden items matching the current filters.
- Move items using the circular folder icon beneath the eye, or right-click a thumbnail for folder actions. Align the folder manager's names, fields and buttons.

### Project discovery

- Add **Find projects** to Workspace, Projects and the empty state. Review suggested folders and project counts before adding them to Settings; one folder can contain multiple projects.
- Search Unreal/Epic history and likely locations first with a bounded **Quick search**. Use **Full scan** for deeper locations or choose a folder directly. Show results during scanning, allow cancellation, and skip asset/source folders inside recognized projects.

### Plugin updates

- Start updates directly from Library cards and list rows. Update the selected plugin for its targeted engine while keeping other engine updates available.
- Show **Updating** with a spinner on the active plugin button and prevent repeated clicks. Follow transfer progress on Downloads.
- Add the optional **Wait for builds listed in the Fab library** setting. It waits for the exact Windows package build to appear in library metadata; this is not a publisher-approval check. The setting is off by default, preserving existing behavior.

### Interface fixes

- Keep dropdowns in the selected launcher theme when Windows uses a different appearance.
- Use larger, squarer checkboxes with blue checked states, lighter hover feedback and readable labels.
- Show tooltips immediately throughout the launcher.

### Known limitations

- Windows 10/11 x64 only. Linux and macOS support are not included.
- Installer and portable builds remain unsigned. Windows may show security prompts.

## 1.2.2 - 2026-10-17

### Launcher updates

- Keep final installer verification and update preparation off the UI thread. Continue processing project clone completion while minimized or hidden.
- Supervise setup from outside the installed launcher. Reopen the installed launcher once after success, cancellation or failure; explain failed updates and leave retrying to the user. If reopening fails, show manual recovery instructions and the setup log location.
- Preserve installer digest checks, active-operation protection, startup choices and the Windows desktop handoff that protects redirected Unreal cache folders.

### Internal architecture

- Give plugin update comparisons one owner shared by the engine dialog, Library and Available Updates.
- Centralize engine operation transitions, cancellation eligibility and retained resume plans; release busy state when a worker disconnects.

### Known limitations

- Installer and portable builds remain unsigned. Windows may show security prompts.
- Recovery improvements apply to updates started from 1.2.2 or later. When updating from 1.2.1, reopen the launcher manually if setup fails or is cancelled.

## 1.2.1 - 2026-10-17

### Launcher updates

- Add **Update launcher** for installed editions: download and verify the release installer, wait for active operations, install into the existing location and restart through the Windows desktop.
- Verify the installer against GitHub's SHA-256 release asset digest and size. Failed or cancelled downloads leave the current installation running.
- Preserve startup and shortcut choices during automatic updates. Portable editions keep downloading the ZIP for manual replacement.
- Existing 1.2.0 users need to install this release manually once to enable the new updater for future releases.

### Installation fix

- Start the launcher through the Windows desktop when **Launch after setup** is selected. This prevents inherited installer restrictions from blocking Unreal Editor's cache folders when they use junctions or symbolic links.
- Keep the installer's security settings enabled. If the desktop handoff is unavailable, show instructions to open the installed launcher from its shortcut.

### Known limitations

- Final installer verification can briefly make the launcher unresponsive on slow storage.
- If an update is waiting for a project clone that finishes while the launcher is minimized or hidden, restore the launcher window so the update can continue.
- If setup fails or is cancelled after the launcher closes, reopen the launcher manually.
- Installer and portable builds remain unsigned. Windows may show security prompts.

## 1.2.0 - 2026-10-17

### Plugin updates

- Check up to four plugins concurrently, reuse HTTP connections and access tokens, and show results as each check finishes. Recent results are cached for five minutes per account and engine, with changed plugin descriptors and installation receipts checked again.
- Clear completed updates immediately across Library, Available Updates and engine dialogs. Preserve updates for other engines and unfinished batch items, and prevent older background checks from restoring cleared notices.
- Show matching compatible versions as **Up to date** and plugins absent from the connected Fab library as **Not available through Fab**. Failed checks and replacement builds remain distinct.
- Improve matching against the complete owned catalog, including publisher namespaces, shortened artifact names, Fab URLs and Epic launcher links. Keep package identity, engine compatibility, ambiguity and downgrade checks.
- Save artifact/build receipts and read matching Epic installation records to detect replacement builds even when a publisher reuses a version label. Support the FabLauncher export integration's separate update feed.
- Refresh the engine plugin dialog with underline tabs, a combined search/action toolbar and highlighted update rows. Keep direct Update and Remove actions, add an installed-folder button, and simplify status summaries and progress text.

### Downloads and engine installations

- Add live **Download**, **Read** and **Write** graphs to engine and plugin installation activity, using measured network and file I/O. Show compressed package size separately from prepared file size and retain the Stop transfer action.
- Reuse verified cached data without redundant reads while retaining size and SHA-1 validation. Corrupt cached data is rejected and fetched again.
- Load engine installation options automatically when opening the install dialog from Workspace or Engine versions.
- Hide installed engine versions from the new-engine picker and prevent duplicate installs. Newer hotfixes remain available.
- Move engine releases closer to the toolbar, add row hover highlighting and move Epic verification details to the footer.

### Library and responsiveness

- Add an **Available Updates** Library tab and category filter, with one count per item and links to the affected engine's plugin updates.
- Load saved Library data off the UI thread, display first-time sync pages progressively and publish listing details incrementally. Reuse the owned catalog across engine checks and thumbnail connections without decoding images twice.
- Save completed metadata batches during long refreshes and back off failed detail requests for five minutes. Optional metadata continues loading in the background without a blocking missing-details notice.
- Hide legacy Marketplace-only entries from Library cards and filters while retaining the official Fab UE Plugin and the complete catalog needed to match installed plugins.
- Synchronize type tabs and category filters, highlight cards with available updates, and show Library counts and sync progress consistently.

### Interface consistency

- Standardize action buttons across the app on 14-pixel text, 32-pixel height and compact padding. Blue buttons share the same lighter hover color; destructive actions retain red hover styling.
- Use consistent grid/list icons, dropdown and context-menu styling, scrollbar sizing and spacing across pages.
- Make engine cards more compact and distribute project and Library grid columns evenly. Fit full thumbnail artwork, round image corners and align project images to the top of their frames.
- Add Recently opened, Name A-Z and Name Z-A sorting to Projects and Workspace.
- Align page headers, dividers and search/filter rows. Add the Settings header divider, darker section backgrounds and more space beside its scrollbar.
- Match Downloads section backgrounds, retain the activity card border on the Downloads page and remove the redundant ACTIVE heading.
- Improve installation loader and checkbox contrast, center and enlarge the plugin dialog close icon, and remove redundant plugin counts and explanatory labels.

### Upgrade notes

- Installer and portable builds are included with SHA-256 checksums. Both remain unsigned.
- Finish transfers and exit the launcher before replacing an installed build. Engine installations, projects and saved preferences are retained.

## 1.1.0 - 2026-10-15

### Launcher updates

- Check for a new stable launcher release in the background at startup and once a day while open, with a manual check in Settings.
- Show an update notice in the sidebar and links to release notes and the installer or portable ZIP appropriate to the running build.
- Checks use public GitHub release metadata without account credentials. Downloads and installation remain manual, so checks do not interrupt transfers or restart the app.
- Version 1.0.0 users need to download this release manually to receive future update notifications.

### Library

- Added engine-version filtering and **Latest update** sorting, now the default. Listing dates load in the background; items without a known date appear last.
- Expanded search to descriptions, tags, and publisher names, with title matches first. Cached listing details improve responsiveness; incomplete metadata is indicated in the UI.
- Library titles open Fab in the default browser.
- Made grid thumbnails the same size as project thumbnails and moved the details icon to the thumbnail's top-right corner, fitting more cards across the window.

### Plugin updates

- Improved matching for Fab plugins with missing marketplace identifiers, using package identity and owned library content. Ambiguous matches remain blocked.
- Added support for Fab listing identifiers that do not map to the legacy Epic catalog identifier.
- Compare readable version names when publishers reuse the numeric version counter. Keep engine compatibility checks and downgrade protection.
- Distinguish unknown update status, missing compatible builds, and unmatched listings from confirmed up-to-date plugins.

### Projects and navigation

- Project category menus list existing categories first, followed by **Add** and, when assigned, **Remove from category**.
- Empty categories can be removed from their tab's context menu or the category manager. Hidden projects still count as category members.
- Improved the category-name field's spacing.
- Read last-opened times from Unreal Editor's local recent-project history, including launches outside this launcher. Unknown times are labeled explicitly.
- Increased mouse-wheel scrolling speed and unified scrollbar styling across pages. Scrollbar thumbs keep a usable minimum size on large lists.

### Background behavior and portable builds

- Fixed an event-loop busy wait while the window was hidden in the tray. Hidden/minimized windows also skip UI rendering and UI-only scans; workers and scheduled release checks continue.
- Made tray **Exit** explicitly request normal shutdown and remove the tray icon, without waiting for a hidden-window repaint.
- Portable builds now minimize to the taskbar and exit when **X** is clicked. They never create a tray icon, including for completion notifications.
- Installed builds retain close-to-tray behavior. Both variants save preferences during normal shutdown.

### Upgrade notes

- Finish active downloads and exit the launcher before installing. Setup refuses to replace a running instance.
- Launcher installation and uninstallation do not remove Unreal projects or installed engines. Explicit in-app removal actions still remove the selected content.
- This release is unsigned. Checksums are supplied with the installer and portable ZIP.
- Plugin update detection has automated regression coverage and live catalog checks; a complete real older-to-newer ACF installation was not available for end-to-end testing.

## 1.0.0 - 2026-10-15

Initial community release: project discovery and organization; engine installation, verification and removal; owned Fab library browsing; engine plugin management; download progress and activity history; dark/light themes; optional Windows startup.
