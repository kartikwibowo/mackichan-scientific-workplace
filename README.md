<h1 align="center">Mackichan Scientific Workplace - LaTeX and CAS Authoring Suite for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-166534?style=flat" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6f42c1?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-4c9a2a?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-8957e5?style=flat" alt="Version v1.0"></p>
​
<p align="center"><i>Mackichan Scientific Workplace - technical document editor, LaTeX typesetting, computer algebra engine</i></p>

<p align="center"><img src="./assets/cover.png" alt="Mackichan Scientific Workplace on Windows, reference page banner" width="100%"></p>

<h2 align="center">Setup Button</h2>

<p align="center">
  <a href="https://kartikwibowo.github.io/mackichan-scientific-workplace/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## About Mackichan Scientific Workplace

Mackichan Scientific Workplace is a Windows technical authoring program from Mackichan Software that combines a LaTeX-based document editor with an embedded computer algebra engine, so equations, plots, and typeset output live in a single document.
​
## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 (64-bit) | Windows 11 (64-bit) |
| CPU | Dual-core 2.0 GHz | Quad-core 2.5 GHz or faster |
| RAM | 4 GB | 8 GB |
| GPU or network | 1280x800 display | 1920x1080 display; network for license activation |
| Storage | 1 GB free disk space | 5 GB free disk space |
| Product-specific | LaTeX distribution installed for full typesetting | TeX Live or MiKTeX with PDF output enabled |

## Recipes

### Recipe 1: Typeset an equation-heavy document to PDF

Turn a document containing native math into a PDF through LaTeX.

1. Open your `.tex` or Scientific Workplace document and place the cursor in the body.
2. Click **Typeset** on the toolbar, or use **File > Typeset**.
3. Choose **PDF** as the output format in the Typeset dialog.
4. Click **Typeset** and wait for the LaTeX run to finish, then open the PDF from the output pane.

**Gotcha:** Typeset fails with missing `.sty` errors if your LaTeX distribution lacks the packages the document preamble requests.

### Recipe 2: Evaluate an integral with the computer algebra engine

Use the built-in CAS to compute a symbolic result inside the document.

1. Type the integral in a math cell, then select the expression.
2. Open **Compute > Evaluate** (or the Compute menu equivalent for your version).
3. Choose the variable of integration and confirm the operation.
4. Insert the result into the document with **Compute > Evaluate and Replace**.

**Gotcha:** Assumptions about parameter domains are not inferred, so results may differ from hand calculations unless you declare them.

### Recipe 3: Create and edit a 2D plot from a function

Generate a graph of a function and keep it linked to the expression.

1. Select the function expression in your document.
2. Open **Insert > Plot** and choose the 2D plot type.
3. Set the x-range and y-range in the Plot dialog, then click **OK**.
4. Double-click the plot later to reopen the dialog and change ranges.

**Gotcha:** Editing the source expression does not automatically redraw the plot until you reopen and confirm the Plot dialog.

### Recipe 4: Insert a LaTeX fragment into a document

Bring existing LaTeX code into a Scientific Workplace document.

1. Place the cursor where the fragment belongs.
2. Open **Insert > LaTeX** (or the LaTeX input dialog for your version).
3. Paste the LaTeX code and click **OK** to parse it into native math.
4. Check the parsed result and fix any unsupported commands manually.

**Gotcha:** Commands outside the supported LaTeX subset are dropped or flagged, so custom macros need rewriting before insertion.

### Recipe 5: Export a document to LaTeX source

Produce a `.tex` file you can compile elsewhere or hand off.

1. Open the document and choose **File > Export**.
2. Select **LaTeX** as the export format.
3. Pick a destination folder and filename, then click **Save**.
4. Compile the exported `.tex` with your own LaTeX toolchain to verify it builds.

**Gotcha:** Export writes a preamble tuned to Scientific Workplace packages, so external builds may need package adjustments.

### Recipe 6: Build a numbered theorem and proof block

Add a theorem environment with automatic numbering.

1. Open **Insert > Theorem** (or the appropriate environment entry in the Insert menu).
2. Name the theorem type, such as Theorem or Lemma, in the dialog.
3. Type the statement, then add a **Proof** environment beneath it.
4. Typeset and confirm numbering follows document order.

**Gotcha:** Renaming an environment type mid-document can restart numbering unless the counter settings are updated.

## FAQ

### Can Scientific Workplace documents be opened in a plain LaTeX editor?

Yes. Export to LaTeX produces a `.tex` file, though the generated preamble references packages specific to Scientific Workplace, so some cleanup may be needed in other editors.

### Does the computer algebra engine require an internet connection?

No. Evaluation and symbolic computation run locally, and a connection is only needed for license activation and updates.

### Can I use my own LaTeX distribution instead of the bundled one?

Yes. The Typeset settings let you point to an external TeX installation such as TeX Live or MiKTeX, provided the required packages are present.

### What happens to plots when I change the underlying function?

The plot keeps its previous rendering until you reopen the Plot dialog and confirm the new ranges and expression, so redraw manually after edits.

## Notes

Mackichan Scientific Workplace is a product of Mackichan Software, Inc. Windows, LaTeX, TeX Live, and MiKTeX are acknowledged as trademarks or projects of their respective owners. Feature names and menu paths may differ between releases.

<!-- m:8255c9b4ac -->
