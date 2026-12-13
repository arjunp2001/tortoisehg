<h1 align="center">Tortoisehg - Mercurial GUI client on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-2b8a3e?style=flat&labelColor=161b22" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1f6feb?style=flat&logo=windows&logoColor=white&labelColor=161b22" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat&labelColor=161b22" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-0a65c2?style=flat&labelColor=161b22" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-v1.0-1668b0?style=flat&labelColor=161b22" alt="Release v1.0"></p>

<p align="center"><i>Tortoisehg - Mercurial client, Windows shell integration, commit history browser, repository sync</i></p>

<p align="center"><img src="./assets/cover.png" alt="Tortoisehg on Windows, reference page banner" width="100%"></p>

<h2 align="center">▶️ Windows Installer</h2>

<p align="center">
  <a href="https://arjunp2001.github.io/tortoisehg/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Tortoisehg

TortoiseHg is a graphical front-end for the Mercurial distributed version control system, developed by the TortoiseHg project. It adds Windows Explorer shell integration, a commit history viewer, and repository synchronization tools on top of the `hg` command line.
​
## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 7 SP1 | Windows 10/11 64-bit |
| CPU | 1 GHz | Dual-core 2 GHz or faster |
| RAM | 512 MB | 2 GB or more |
| Network | Not required for local repos | Broadband for clone and push |
| Storage | 100 MB for install | 500 MB plus repo size |
| Mercurial | Bundled 6.x runtime | Matching `hg` on PATH |

## Recipes
​
### Recipe 1: Create a repository from a folder

Turn an existing project folder into a tracked Mercurial repository.

1. Right-click the folder in Explorer and choose **TortoiseHg > Create Repository Here**.
2. Accept the default `.hg` location and click **Create**.
3. Open **HG Workbench** from the same menu to confirm the empty history view.
4. Add files, then right-click the folder and pick **Hg Commit** to record the first changeset.

**Gotcha:** Files matched by a `.hgignore` pattern will never appear in the commit dialog until you edit that file.

### Recipe 2: Commit a selected set of files

Record only the files you intend to, not everything modified.

1. Right-click the working folder and select **Hg Commit**.
2. In the file list, uncheck files you do not want in this changeset.
3. Type a commit message in the top pane.
4. Click **Commit** (or **Commit and Push** if a remote is configured).

**Gotcha:** Unchecked files stay modified in the working directory, so a later commit will offer them again.

### Recipe 3: Browse and inspect history in Workbench

Find when a specific change landed and who made it.

1. Open **TortoiseHg > HG Workbench** from the repository folder.
2. Use the filter bar to search by user, date range, or keyword.
3. Click a changeset to see its diff in the lower panel.
4. Right-click a file in the diff and choose **Annotate** to blame each line.

**Gotcha:** The filter applies to the loaded revision set only, so widen the revset in the filter dropdown to search older history.

### Recipe 4: Push local changes to a remote

Send your local changesets to a shared server.

1. Open **HG Workbench** and click the **Synchronize** toolbar button.
2. Confirm the remote path in the URL dropdown, or add one via **Configure**.
3. Click **Push** to send outgoing changesets.
4. Check the log pane for "pushed" confirmation.

**Gotcha:** A push that creates new remote heads is rejected by default; pull and merge first if the remote has moved ahead.

### Recipe 5: Merge a branch and resolve conflicts
​
Combine another branch into your current one.

1. In **HG Workbench**, right-click the target branch head and choose **Merge with Local**.
2. Click **Merge** in the confirmation dialog.
3. For conflicted files, right-click and pick **Resolve** to open the three-way merge tool.
4. Save the merged file, mark it resolved, then commit the merge changeset.

**Gotcha:** Closing the merge tool without saving leaves the file unresolved, and the commit button stays disabled until every conflict is marked.

### Recipe 6: Revert uncommitted edits to a file

Throw away local changes to a file you no longer want to keep.

1. Right-click the modified file in Explorer and choose **TortoiseHg > Revert Files**.
2. Verify the file is listed and checked in the revert dialog.
3. Leave **Discard changes without backup** unchecked if you want a `.orig` file kept.
4. Click **Revert**.

**Gotcha:** Reverting a file that was just added removes it from tracking entirely, not just its edits.
​
## FAQ

### How do I switch TortoiseHg to a different Mercurial version?

Point the **Settings > TortoiseHg > Mercurial** path at another `hg.exe`, or rely on the bundled runtime. Restart Workbench afterward so the new version is detected.

### Why does the commit dialog show files I never touched?

Those are usually mode or line-ending changes from an editor. Check `.hgrc` for `eol` settings and review the diff before including them.

### Can I use TortoiseHg alongside the command line `hg`?

Yes. Both read the same `.hg` store, and Workbench refreshes when you reload. Keep the CLI and GUI versions close to avoid store format warnings.

### What is the shelve feature for?

Shelve stashes uncommitted changes into a temporary patch so you can switch tasks or pull cleanly. Restore them later from **Repository > Shelve** in Workbench.

## Notes

TortoiseHg is an independent open source project; Mercurial and Windows are trademarks of their respective owners. This page is not affiliated with or endorsed by the Mercurial project or Microsoft. Feature names and dialog labels reflect the current TortoiseHg release.

<!-- m:835929b28f -->

