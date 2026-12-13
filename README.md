<h1 align="center">Texmaker - LaTeX Editor and PDF Preview Tool on Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Stable-2b8a3e?style=flat" alt="Status Stable">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-0a65c2?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-2563eb?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Release-2026-1668b0?style=flat" alt="Release 2026"></p>

<p align="center"><i>Texmaker - LaTeX editor, syntax highlighting, PDF preview, code completion</i></p>

<p align="center"><img src="./assets/cover.png" alt="Texmaker on Windows, reference page banner" width="100%"></p>

<h2 align="center">🛠️ Windows Install Guide</h2>

<p align="center">
  <a href="https://carvalhocarmen1992.github.io/texmaker/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Texmaker

Texmaker is a free, cross-platform LaTeX editor created by Pascal Brachet. It bundles a code editor with syntax highlighting and completion, a built-in PDF viewer, and one-click compile commands, so Windows users can write, build, and inspect typeset documents without leaving the application.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 7 SP1 | Windows 10/11 64-bit |
| CPU | 1 GHz single core | 2 GHz dual core or better |
| RAM | 512 MB | 2 GB or more |
| Network | Not required after install | Internet for package updates |
| Storage | 200 MB for Texmaker | 500 MB plus space for a LaTeX distribution |
| LaTeX engine | MiKTeX or TeX Live installed separately | MiKTeX with automatic package install enabled |

## Recipes

### Recipe 1: Compile a first document to PDF

Build a minimal `.tex` file and view the resulting PDF inside Texmaker.

1. Open **File > New** and type a document with `\documentclass{article}`, `\begin{document}`, `Hello`, and `\end{document}`.
2. Save it with **File > Save As** using the `.tex` extension.
3. Press **F6** (Quick Build) to compile, or pick **Tools > PDFLaTeX** from the menu.
4. Click the PDF viewer tab at the bottom to inspect the output.

**Gotcha:** Quick Build does nothing meaningful until a LaTeX distribution such as MiKTeX or TeX Live is installed and on the system PATH.

### Recipe 2: Turn on automatic spelling and syntax checks

Enable spell checking and syntax highlighting so typos surface while you type.

1. Open **Options > Configure Texmaker**.
2. Go to the **Editor** tab and tick **Spelling** with your preferred dictionary.
3. Confirm **Syntax highlighting** is enabled and choose a color scheme.
4. Click **OK**, then reload or reopen your `.tex` file to apply the changes.

**Gotcha:** The spelling dictionary list depends on the language pack installed with Texmaker; missing dictionaries leave the checker silent.

### Recipe 3: Jump between a source line and its PDF location

Use SyncTeX to move the cursor between code and the rendered page.

1. Compile with **F6** so a `.synctex.gz` file is produced next to the PDF.
2. In the editor, place the cursor on a paragraph and press **Ctrl+Space** (or the SyncTeX button) to highlight it in the PDF.
3. In the PDF viewer, right-click a location and choose **Go to source** to jump back to the matching line.
4. Verify that SyncTeX is enabled under **Options > Configure Texmaker > Pdf Viewer**.

**Gotcha:** SyncTeX mapping breaks if the PDF was compiled by an external tool or with SyncTeX disabled, so rebuild from within Texmaker.

### Recipe 4: Insert a figure and compile with the right engine

Add a graphic and build it so the image appears in the PDF.

1. Upload or copy the image into the project folder, or use **Wizard > Quick Start** for a template.
2. Insert `\usepackage{graphicx}` in the preamble and add `\includegraphics{filename}` inside a `figure` environment.
3. Select **XeLaTeX** or **PDFLaTeX** from the **Tools** menu depending on image format.
4. Press **F6** to compile and check the figure in the PDF viewer.

**Gotcha:** PDFLaTeX accepts PNG and JPG but not EPS without conversion; switch engines or convert the file first.
​
### Recipe 5: Add a bibliography with BibTeX

Attach a `.bib` database and generate citations and a reference list.

1. Create `refs.bib` with entries and add `\bibliography{refs}` plus `\bibliographystyle{plain}` to the document.
2. Insert `\cite{key}` wherever a reference is needed.
3. Compile with **F6** (PDFLaTeX), then run **Tools > BibTeX**, then compile twice more.
4. Confirm the citations and bibliography appear in the PDF viewer.

**Gotcha:** BibTeX must run after the first LaTeX pass and before the final passes; a single compile will leave citations as question marks.

### Recipe 6: Customize the Quick Build command

Change what F6 does so it matches your compile chain.

1. Open **Options > Configure Texmaker**.
2. Select the **Quick Build** tab.
3. Choose a predefined chain or select **User** and assemble commands from the dropdowns.
4. Click **OK** and press **F6** to test the new sequence.

**Gotcha:** A custom user chain runs in the order listed, so placing BibTeX or makeindex steps in the wrong position produces stale output.

## FAQ

### Can Texmaker open and edit existing `.tex` files from other editors?

Yes. Texmaker opens any plain `.tex` file via **File > Open** and applies its own syntax highlighting; project structure and encoding settings may need adjustment in the configuration dialog.

### Does Texmaker include its own LaTeX compiler?

No. Texmaker is an editor and viewer front end. Compilation is performed by an external distribution such as MiKTeX or TeX Live, which must be installed separately.

### How do I change the interface language in Texmaker?

Go to **Options > Configure Texmaker**, open the **General** tab, and select a language from the **Language** dropdown. Restarting the application applies the change consistently.

### Where does Texmaker store user settings such as custom commands?
​
Settings are kept in the app's configuration file, editable through **Options > Configure Texmaker**. There is also a **Reset Settings** option if a custom command breaks compilation.

## Notes

Texmaker is developed by Pascal Brachet and distributed under the GPL. Windows, MiKTeX, TeX Live, and related names are trademarks of their respective owners. This page describes Texmaker as supplied; behavior may differ across releases, so check the official Texmaker documentation for the exact version you install.

<!-- m:fae164218c -->
