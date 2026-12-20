# Resource usage
(authored by agents unless marked 🧑)

Static review on 2026-12-20 at `06b8968adf033c7cdf379da7b8e5d6e511773240`. Peak RAM and scratch use are unknown. Rust compilation writes dependencies, intermediate objects and linked binaries under the Cargo target directory.

The preprocessor reads a whole book from stdin, collects mutable chapter references and uses Rayon to match paths and construct padded content. It writes JSON to stdout. CPU scales with chapter count, patterns and text size. The original book and replacement strings can coexist. No repeated disk writes were apparent in this path.

CI runs cargo test --workspace and cargo clippy --workspace. The repository has no build.rs or tracked Cargo.lock. The manifest uses the published mdbook-preprocessor 0.5.4 requirement, Rayon, regex and derive macros. Review the resolved versions, build scripts and procedural macros before executing them. Limit Cargo and Rayon to one worker. Use one small nested book to exercise header and footer output because the source has no unit tests.
