# Project graph

[Italiano](../GRAPH.md) · **English**

The graph links Rust code, scripts and documentation. It is generated with graphify,
lives in `graphify-out/`, and mainly helps agents find their way without reading
everything.

| File | Use |
| --- | --- |
| `graphify-out/graph.json` | Graph data: this is the file to query |
| `graphify-out/GRAPH_REPORT.md` | Report: central nodes, communities, links |
| `graphify-out/manifest.json` | State of the files already read, for updates |
| `graphify-out/graph.html` | **No longer updated**: unusable with thousands of nodes |

## Updating

From the repository root, after changing code or documentation:

```powershell
graphify update .
git restore graphify-out/graph.html
```

The second command is needed because `graphify update` rewrites the HTML whenever the
graph stays under 5,000 nodes. If the code has shrunk, `graphify update` refuses to
shrink the graph: add `--force`. Do not commit the `graphify-out/YYYY-MM-DD/` backup
folder that may appear.

Updating uses no language model and no API key. From documents it reads headings and
structure, not the meaning of the text.

## Querying

```powershell
graphify query "how does the simulation day advance"
graphify explain "NationEconomy"
graphify path "economy.rs" "war.rs"
graphify affected "NationEconomy"
```

The graph does not replace `cargo fmt`, `cargo clippy`, the tests or the build.
