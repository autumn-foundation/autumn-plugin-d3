//! The tasks of this repository. Each CI step runs one of them.

use crate::{SELF_CHECK, Step, Task};

/// The tasks, in the order of `cargo xtask list`.
pub const TASKS: &[Task] = &[
    Task {
        name: "fmt",
        about: "Check the format of each crate.",
        steps: &[Step::Cargo(&["fmt", "--all", "--", "--check"])],
    },
    Task {
        name: "clippy",
        about: "Lint each target with warnings denied (pedantic and nursery).",
        steps: &[Step::Cargo(&[
            "clippy",
            "--locked",
            "--all-targets",
            "--",
            "-D",
            "warnings",
        ])],
    },
    Task {
        name: "self-check",
        about: "Lint and test the xtask crate: the task table and the CI guards.",
        steps: SELF_CHECK,
    },
    Task {
        name: "test",
        about: "Run the tests, then the README and API doc examples.",
        steps: &[
            Step::Cargo(&["test", "--locked", "--all-targets"]),
            Step::Cargo(&["test", "--locked", "--doc"]),
        ],
    },
    Task {
        name: "doc",
        about: "Build the API docs with warnings denied.",
        steps: &[Step::CmdEnv(
            "warnings",
            &[("RUSTDOCFLAGS", "-D")],
            &["cargo", "doc", "--locked", "--no-deps"],
        )],
    },
    Task {
        name: "coverage",
        about: "Run the library tests with coverage. Fail under 85% of the lines.",
        steps: &[Step::Cargo(&[
            "llvm-cov",
            "--locked",
            "--lib",
            "--fail-under-lines",
            "85",
            "--summary-only",
        ])],
    },
    Task {
        name: "msrv",
        about: "Check the library on the MSRV toolchain (1.97.0).",
        steps: &[Step::Toolchain("1.97.0", &["check", "--locked", "--lib"])],
    },
    Task {
        name: "js",
        about: "Run the parse.js unit tests. Fail under 85% of the parse.js lines.",
        steps: &[Step::Cmd(
            "node",
            &[
                "--test",
                "--experimental-test-coverage",
                "--test-coverage-include=assets/parse.js",
                "--test-coverage-lines=85",
                "tests/js/*.test.mjs",
            ],
        )],
    },
    Task {
        name: "e2e-setup",
        about: "Install the npm packages and Playwright Chromium (with system packages).",
        steps: &[
            Step::Cmd("npm", &["ci"]),
            Step::Cmd("npx", &["playwright", "install", "--with-deps", "chromium"]),
        ],
    },
    Task {
        name: "e2e",
        about: "Build the fixture and demo apps, then run the browser tests (init.js line coverage >= 95%). Run e2e-setup first.",
        steps: &[
            Step::Cargo(&[
                "build",
                "--locked",
                "--example",
                "e2e_fixture",
                "--example",
                "d3_demo",
            ]),
            Step::Cmd("npm", &["run", "test:e2e"]),
        ],
    },
];

/// The tasks of `cargo xtask ci`, in the order of the CI jobs.
pub const CI: &[&str] = &[
    "fmt",
    "clippy",
    "self-check",
    "test",
    "doc",
    "coverage",
    "msrv",
    "js",
    "e2e-setup",
    "e2e",
];

/// The tasks that only run locally. CI does not run them.
pub const LOCAL: &[&str] = &[];
