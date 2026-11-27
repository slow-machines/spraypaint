# Windows console escape handling

Research for issue #3. Sources were read on 2026-11-28; source-code links point
at each project's default branch as of that date. Anything marked
**unverified** could not be traced to a primary source and should not be relied
on without a test on real Windows.

## Question

What does a Rust crate have to do for ANSI escapes to render on Windows today?

## Short answer

- A classic console window (`conhost.exe`) only interprets escapes when the
  `ENABLE_VIRTUAL_TERMINAL_PROCESSING` output mode is set on the screen buffer.
  It is not one of the modes enabled when a screen buffer is created, so
  someone (the program, its parent shell, or a registry default) has to turn it
  on.
- Anything hosted through ConPTY (Windows Terminal, the VS Code terminal,
  recent mintty/MSYS2) gets that mode on by default in current conhost source.
- Turning it on is two Win32 calls (`GetConsoleMode`, `SetConsoleMode`). Both
  are FFI, so they need `unsafe` in the calling crate or a dependency that
  wraps them. The Rust standard library does not do it.
- Peer crates split three ways: enable it automatically (`yansi`, `anstream`,
  `crossterm`), offer an opt-in function (`colored`, `anstyle-query`,
  `enable-ansi-support`), or do nothing (`owo-colors`, `supports-color`).
- There is no Windows API for "does this terminal do 24-bit colour". Everyone
  uses environment-variable heuristics or assumes it once VT is enabled.

## 1. Which consoles process escapes by default

### Classic console host (conhost)

- VT sequences are "intercepted by the console host when written into the
  output stream, if the ENABLE_VIRTUAL_TERMINAL_PROCESSING flag is set on the
  screen buffer handle".
  <https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences>
- The flag is `0x0004`. The mode-flag reference says that when a screen buffer
  is created "both output modes are enabled by default", directly above a table
  that begins with `ENABLE_PROCESSED_OUTPUT` and `ENABLE_WRAP_AT_EOL_OUTPUT`;
  `ENABLE_VIRTUAL_TERMINAL_PROCESSING` is a later row and is not one of those
  two.
  <https://learn.microsoft.com/en-us/windows/console/setconsolemode>
- In the open-source conhost, a new screen buffer gets the flag only if the
  default VT level is non-zero, which happens "if VirtualTerminalLevel is set
  to !=0 in the registry, or when conhost is started in conpty mode".
  <https://github.com/microsoft/terminal/blob/main/src/host/screenInfo.cpp>
  `VirtualTerminalLevel` is a documented `REG_DWORD` console setting.
  <https://github.com/microsoft/terminal/blob/main/doc/ConsoleHostSettings.md>
- Which Windows release first shipped the flag: **unverified** against a
  Microsoft source. `supports-color` asserts "since Windows 10 version 1511" in
  a code comment and `yansi` says "beginning with the Windows 10 Anniversary
  Update"; these disagree and neither is a primary source.
  <https://github.com/zkat/supports-color/blob/main/src/lib.rs>
  <https://github.com/SergioBenitez/yansi/blob/master/src/lib.rs>
  Microsoft's own sample only says a group of sequences was "added in the
  Anniversary Update for Windows 10".
  <https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#samples>
- On systems that predate the flag, `SetConsoleMode` fails and `GetLastError`
  returns `ERROR_INVALID_PARAMETER`; Microsoft calls this "the current mechanism
  to determine when running on a down-level system".
  <https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#example-of-enabling-virtual-terminal-processing>
- Whether `cmd.exe` and PowerShell leave the flag set for child processes in a
  classic console window: **unverified** (no primary source found; needs a
  test).

### ConPTY hosts (Windows Terminal, VS Code)

- ConPTY (`CreatePseudoConsole`) requires Windows 10 version 1809 or later.
  <https://learn.microsoft.com/en-us/windows/console/createpseudoconsole>
- When conhost is started for a ConPTY client it sets the default VT level to
  1: "Let's just always enable VT processing by default for conpty clients ...
  If an application _doesn't_ want VT processing, it's free to disable this
  setting, even in conpty mode."
  <https://github.com/microsoft/terminal/blob/main/src/host/srvinit.cpp>
  (change made for <https://github.com/microsoft/terminal/issues/1965>, closed
  2019-09-23). Which inbox Windows build first carried that change is
  **unverified**; Windows Terminal ships its own conhost build
  (`openconsole.exe`), per
  <https://learn.microsoft.com/en-us/windows/console/ecosystem-roadmap>.
- Windows Terminal sets `WT_SESSION` and `WT_PROFILE_ID` in the environment of
  the processes it launches.
  <https://github.com/microsoft/terminal/blob/main/src/cascadia/TerminalConnection/ConptyConnection.cpp>
  A code search of microsoft/terminal for `COLORTERM` returned no hits on
  2026-11-28, so Windows Terminal does not appear to set it.
- VS Code's integrated terminal uses ConPTY when the Windows build number is
  18309 or higher.
  <https://github.com/microsoft/vscode/blob/main/src/vs/platform/terminal/node/terminalProcess.ts>
  It sets `TERM_PROGRAM=vscode` and `COLORTERM=truecolor`.
  <https://github.com/microsoft/vscode/blob/main/src/vs/workbench/contrib/terminal/common/terminalEnvironment.ts>
  What VS Code does on builds below 18309 (winpty) is **unverified**.

### mintty / Git Bash

- mintty is not a Windows console: "mintty is not a 'real' console, all its
  magic is done with pipes" (ConEmu author's description).
  <https://conemu.github.io/en/CygwinAnsi.html>
  A program writing to it without ConPTY therefore holds a pipe handle, and
  `GetConsoleMode`/`SetConsoleMode` do not apply: redirected standard handles
  "can only be used by the ReadFile and WriteFile functions".
  <https://learn.microsoft.com/en-us/windows/console/console-handles>
- mintty itself interprets escapes, including 24-bit SGR (`38;2;R;G;B`).
  <https://github.com/mintty/mintty/wiki/Tips>
- mintty sets `TERM` from its `Term` setting, default `xterm`.
  <https://github.com/mintty/mintty/blob/master/docs/mintty.1>
  That man page does not mention `COLORTERM`. The `TERM` value Git for Windows
  configures is **unverified**.
- Cygwin 3.1.0+ and MSYS2 releases since 2022-10-28 use ConPTY by default for
  native programs; earlier MSYS2 needs `MSYS=enable_pcon`.
  <https://github.com/mintty/mintty/wiki/Tips>
- Rust's `IsTerminal` recognises the pipe case: a named pipe whose name starts
  with `msys-` or `cygwin-` and contains `-pty` counts as a terminal.
  <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/io/is_terminal/windows.rs>

### ConEmu

- ConEmu processes ANSI itself, by hooking, when two settings are on: "ANSI
  X3.64 / xterm 256 colors" and "Inject ConEmuHk" (the latter "required for
  2-nd level programs, aka started from your shell").
  <https://conemu.github.io/en/AnsiEscapeCodes.html>
- It exports `ConEmuANSI=ON|OFF` to report whether that processing is enabled.
  <https://conemu.github.io/en/ConEmuEnvironment.html>
- It lists 24-bit SGR as supported.
  <https://conemu.github.io/en/AnsiEscapeCodes.html>
- How ConEmu's hook interacts with a program that also sets
  `ENABLE_VIRTUAL_TERMINAL_PROCESSING` on the underlying conhost: **unverified**.

## 2. What enabling `ENABLE_VIRTUAL_TERMINAL_PROCESSING` involves

### The calls

Microsoft's sample is: `GetStdHandle(STD_OUTPUT_HANDLE)`, `GetConsoleMode`, OR
in the flag, `SetConsoleMode`.
<https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#example-of-sgr-terminal-sequences>
The flag reference adds: "Ensure ENABLE_PROCESSED_OUTPUT is set when using this
flag."
<https://learn.microsoft.com/en-us/windows/console/setconsolemode>

### Unsafe or a dependency

- These are foreign functions; every implementation read for this note calls
  them inside `unsafe` (see section 4). The standard library has no safe
  wrapper: its Windows binding list contains `GetConsoleMode` and the
  `ENABLE_VIRTUAL_TERMINAL_PROCESSING` constant but not `SetConsoleMode`.
  <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/pal/windows/c/bindings.txt>
- Two ways to get the declarations:
  - Declare them by hand in an `extern "system"` block, with no dependency.
    `yansi` does this.
    <https://github.com/SergioBenitez/yansi/blob/master/src/windows.rs>
  - Use `windows-sys` (`Win32_System_Console`, `Win32_Foundation`), as
    `anstyle-query`, `colored` and `enable-ansi-support` do. MSRV per crates.io:
    `windows-sys` 0.60.x is 1.60, 0.61.x is 1.71.
    <https://crates.io/crates/windows-sys/versions>
- A crate under `#![deny(unsafe_code)]` therefore needs either a scoped
  `#[allow(unsafe_code)]` (what `colored` does, with the comment "needed here")
  <https://github.com/colored-rs/colored/blob/master/src/control.rs>
  or a dependency that exposes a safe function.

### Per-handle behaviour (stdout vs stderr)

- The mode belongs to the screen buffer, not to the process or the handle:
  "Setting the output modes of one screen buffer does not affect the output
  modes of other screen buffers."
  <https://learn.microsoft.com/en-us/windows/console/setconsolemode#remarks>
- Initially "STDOUT and STDERR are handles of the console's active screen
  buffer", so setting the mode through either one affects both while neither is
  redirected.
  <https://learn.microsoft.com/en-us/windows/console/console-handles>
- A redirected standard handle is not a console handle, so the sample's
  `GetConsoleMode` call fails on it. Opening `CONOUT$` with `CreateFile` returns
  the active screen buffer "even if STDIN and STDOUT have been redirected".
  <https://learn.microsoft.com/en-us/windows/console/console-handles>
  This matters when stdout is piped but stderr is still the console.
- The screen buffer is shared with other processes in the console session.
  Microsoft: applications that change screen-buffer properties "should either
  create their own screen buffer or save the state of the inherited screen
  buffer during startup and restore it at exit".
  <https://learn.microsoft.com/en-us/windows/console/console-screen-buffers>
  None of the peer crates in section 4 restores the mode on exit.

### Failure modes

| Situation | Result | Source |
|---|---|---|
| Handle is a pipe or file (redirected, or mintty without ConPTY) | `GetConsoleMode` fails; nothing to enable | <https://learn.microsoft.com/en-us/windows/console/console-handles> |
| Process has no console (null handle) | Rust treats writes as going to NUL; `anstyle-query` returns an error ("console is detached") | <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/stdio/windows.rs>, <https://github.com/rust-cli/anstyle/blob/main/crates/anstyle-query/src/windows.rs> |
| Console host predates the flag | `SetConsoleMode` returns 0, `ERROR_INVALID_PARAMETER` | <https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#example-of-enabling-virtual-terminal-processing> |
| Handle lacks `GENERIC_READ` | Both calls require that access right | <https://learn.microsoft.com/en-us/windows/console/setconsolemode> |
| "Use legacy console" option is on | **unverified**; expected to fail like a down-level system | <https://learn.microsoft.com/en-us/windows/console/legacymode> (not read in full) |

## 3. What the Rust standard library does and does not do

- `IsTerminal` on Windows returns true for a console device and for
  MSYS/Cygwin pty pipes (see section 1). It says nothing about VT support.
  <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/io/is_terminal/windows.rs>
- Writes to a console handle are converted to UTF-16 and sent through
  `WriteConsoleW`; writes to anything else go out as raw bytes. Escape bytes are
  passed through unchanged either way.
  <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/stdio/windows.rs>
- It never calls `SetConsoleMode`: the function is absent from the standard
  library's generated Windows bindings.
  <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/pal/windows/c/bindings.txt>
  <https://github.com/rust-lang/rust/blob/master/library/std/src/sys/pal/windows/c/windows_sys.rs>
- Consequence: a program that only uses `println!` with embedded escapes
  depends entirely on the screen buffer already having the flag set.

## 4. What peer crates do

| Crate (version read) | Enables VT? | Handle used | On failure | Windows dependency | MSRV |
|---|---|---|---|---|---|
| `yansi` 1.0.1 | Automatically, once, on first styled output (`Condition::DEFAULT`) | `CONOUT$` | Styling disabled globally | none (hand-written `extern "system"`) | 1.63 |
| `anstream` 1.0.0 | Automatically when constructing a stream on a terminal | stdout and stderr | Falls back to the legacy console attribute API (`anstyle-wincon`), else strips | `anstyle-query`, `anstyle-wincon` -> `windows-sys` | 1.66 |
| `anstyle-query` 1.1.5 | Only when `windows::enable_ansi_colors()` is called (safe fn) | stdout, then stderr if a different handle | Returns `Some(false)`; if stdout fails, stderr is not attempted | `windows-sys >=0.60.2, <0.62` | 1.66 |
| `crossterm` (master) | Automatically, once, inside `supports_ansi()` | `CONOUT$` | Treats `TERM` set and not `dumb` as support; otherwise uses WinAPI colour calls | `crossterm_winapi`, `winapi` | not checked |
| `colored` 3.1.1 | Only when `control::set_virtual_terminal(true)` is called | `GetStdHandle(STD_OUTPUT_HANDLE)` | Return values ignored; always `Ok(())` | `windows-sys >=0.48, <=0.61` | 1.80 |
| `enable-ansi-support` 0.3.1 | Only when `enable_ansi_support()` is called | `CONOUT$` | Returns the OS error | `windows-sys 0.61` | 1.71 |
| `owo-colors` 4.4.1 | No | n/a | n/a | none | 1.83 |
| `supports-color` 3.0.2 | No (detection only) | n/a | n/a | none (`is_ci` only) | 1.70 |

Sources, in table order:

- yansi: <https://github.com/SergioBenitez/yansi/blob/master/src/windows.rs>,
  <https://github.com/SergioBenitez/yansi/blob/master/src/condition.rs>,
  <https://github.com/SergioBenitez/yansi/blob/master/src/global.rs>,
  <https://github.com/SergioBenitez/yansi/blob/master/Cargo.toml>
- anstream: <https://github.com/rust-cli/anstyle/blob/main/crates/anstream/src/auto.rs>,
  <https://github.com/rust-cli/anstyle/blob/main/crates/anstream/Cargo.toml>,
  <https://github.com/rust-cli/anstyle/blob/main/crates/anstyle-wincon/src/lib.rs>
- anstyle-query: <https://github.com/rust-cli/anstyle/blob/main/crates/anstyle-query/src/windows.rs>,
  <https://github.com/rust-cli/anstyle/blob/main/crates/anstyle-query/Cargo.toml>,
  <https://crates.io/crates/anstyle-query/versions>
- crossterm: <https://github.com/crossterm-rs/crossterm/blob/master/src/ansi_support.rs>,
  <https://github.com/crossterm-rs/crossterm/blob/master/src/style.rs> (`execute_winapi`),
  <https://github.com/crossterm-rs/crossterm-winapi/blob/master/src/handle.rs>,
  <https://github.com/crossterm-rs/crossterm/blob/master/Cargo.toml>
- colored: <https://github.com/colored-rs/colored/blob/master/src/control.rs>,
  <https://github.com/colored-rs/colored/blob/master/Cargo.toml>
- enable-ansi-support: <https://github.com/sunshowers-code/enable-ansi-support/blob/main/src/lib.rs>,
  <https://crates.io/crates/enable-ansi-support/versions>
- owo-colors: <https://github.com/owo-colors/owo-colors/blob/main/Cargo.toml>,
  <https://github.com/owo-colors/owo-colors/blob/main/README.md>
- supports-color: <https://github.com/zkat/supports-color/blob/main/src/lib.rs>,
  <https://github.com/zkat/supports-color/blob/main/Cargo.toml>

Notes on the table:

- `anstream::AutoStream::always` picks the legacy console API only when the
  stream is a terminal, enabling VT failed, and `TERM` does not indicate ANSI
  support. `always_ansi` tries to enable VT and ignores the result.
  <https://github.com/rust-cli/anstyle/blob/main/crates/anstream/src/auto.rs>
- `owo-colors` advertises "100% safe code" and "Dependency-less by default";
  its optional `supports-colors` feature only adds detection. Its README does
  not mention Windows, and `enable-ansi-support`'s documentation names
  `owo-colors` as a crate it is meant to be paired with.
  <https://github.com/owo-colors/owo-colors/blob/main/README.md>
  <https://github.com/sunshowers-code/enable-ansi-support/blob/main/src/lib.rs>
- `supports-color` on Windows, with `TERM` unset, assumes basic ANSI support on
  any terminal ("reasonable to assume that all Windows terminals support ANSI
  escape sequences"). It does not check or set the console mode.
  <https://github.com/zkat/supports-color/blob/main/src/lib.rs>
- `anstyle-query::term_supports_ansi_color` on Windows returns false when
  `TERM` is unset, `dumb` or `cygwin`, and its doc says "ANSI color support is
  opt-in, rather than assumed" on Windows.
  <https://github.com/rust-cli/anstyle/blob/main/crates/anstyle-query/src/lib.rs>
- `colored`'s README lists "Windows (Powershell)" as supported; nothing in
  `src/lib.rs` calls `set_virtual_terminal` automatically (grep of that file
  for "virtual" found nothing).
  <https://github.com/colored-rs/colored/blob/master/README.md>
  <https://github.com/colored-rs/colored/blob/master/src/lib.rs>

## 5. How truecolour is detected on Windows

- conhost gained 24-bit colour in Windows 10 Insider build 14931.
  <https://devblogs.microsoft.com/commandline/24-bit-color-in-the-windows-console/>
  The public release that first included it is **unverified**.
- Microsoft's VT reference still says that for extended colours "the Windows
  Console will choose the nearest appropriate color from the existing 16 color
  table". That contradicts the blog post and looks stale; which statement holds
  for a given build is **unverified**.
  <https://learn.microsoft.com/en-us/windows/console/console-virtual-terminal-sequences#extended-colors>
- No console API reports colour depth; none of the sources read uses one. What
  each project does instead:

| Project | Truecolour rule on Windows | Source |
|---|---|---|
| `COLORTERM` convention | `COLORTERM=truecolor` or `24bit` | <https://github.com/termstandard/colors> |
| VS Code terminal | Sets `COLORTERM=truecolor` | <https://github.com/microsoft/vscode/blob/main/src/vs/workbench/contrib/terminal/common/terminalEnvironment.ts> |
| Windows Terminal | Sets `WT_SESSION`; no `COLORTERM` found in its source | <https://github.com/microsoft/terminal/blob/main/src/cascadia/TerminalConnection/ConptyConnection.cpp> |
| `anstyle-query::truecolor` | `COLORTERM` only | <https://github.com/rust-cli/anstyle/blob/main/crates/anstyle-query/src/lib.rs> |
| `supports-color` | `COLORTERM`, or `TERM` ending in `direct`/`truecolor`; otherwise level 1 on Windows | <https://github.com/zkat/supports-color/blob/main/src/lib.rs> |
| `crossterm::style::available_color_count` | If VT could be enabled (or `TERM` is set), report `u16::MAX`; test is named `windows_always_truecolor` | <https://github.com/crossterm-rs/crossterm/blob/master/src/style.rs> |
| `yansi`, `colored` | No depth detection in the files read; on/off only | <https://github.com/SergioBenitez/yansi/blob/master/src/condition.rs>, <https://github.com/colored-rs/colored/blob/master/src/control.rs> |

- mintty offers `xterm-direct` as a `TERM` choice, which the
  `supports-color` rule would treat as truecolour.
  <https://github.com/mintty/mintty/blob/master/docs/mintty.1>
- Checking the Windows build number (for example >= 14931) would be another
  route. None of the crates read does this, and it would need a further FFI
  call. Feasibility is **unverified**.

## 6. What spraypaint does today

From `spraypaint/src/detect.rs` at commit `e1d9035`:

- Order: `NO_COLOR`, `FORCE_COLOR`, `COLORTERM`, `TERM`, then under
  `cfg(windows)` `WT_SESSION` or `TERM_PROGRAM=vscode` gives `TrueColor`, then
  `CI`, then `stdout().is_terminal()` gives `Basic16`.
- It never reads or sets the console mode. In a classic conhost window where
  nothing has set the flag, `is_terminal()` is true, `Basic16` is selected, and
  escapes are written to a buffer that will not interpret them.
- Only stdout is examined; a caller styling stderr gets stdout's answer.
- VS Code already sets `COLORTERM=truecolor` (section 1), so the
  `TERM_PROGRAM=vscode` branch is reached only if `COLORTERM` was removed.
- A classic conhost window on a build with 24-bit support is reported as
  `Basic16`, which under-reports rather than breaks.
- `ConEmuANSI` is not consulted.

## Implications for spraypaint

Constraints that bear on every option: MSRV 1.70, `#![deny(unsafe_code)]`, and
a dependency list of `bitflags` and `arrayvec` only. No option is recommended
here.

### Option A: enable VT in-crate

- Hand-declare `GetConsoleMode`/`SetConsoleMode` (and `CreateFileW` if using
  `CONOUT$`) as `yansi` does, under `cfg(windows)`.
- Keeps zero new dependencies and MSRV 1.70.
- Requires a scoped `#[allow(unsafe_code)]`, so the crate can no longer say it
  contains no unsafe code; the FFI signatures become spraypaint's to maintain.
- Needs decisions the peers answer differently: stdout handle versus
  `CONOUT$`; automatic on first use versus explicit call; what to do on failure
  (disable styling like `yansi`, or carry on); whether to restore the mode at
  exit as Microsoft advises (no peer does).
- Mutates console state shared with the parent shell as a side effect of a
  styling call, which is a behaviour a 1.0 would be promising.
- Cannot be exercised by CI on non-Windows hosts.

### Option B: depend on a crate

- `anstyle-query`: safe `enable_ansi_colors()`, MSRV 1.66, handles stdout and
  stderr. Pulls `windows-sys` on Windows only; the allowed range includes
  0.60.2 (MSRV 1.60) and 0.61.x (MSRV 1.71), so holding MSRV 1.70 depends on
  the resolver or a lockfile choosing 0.60.x.
- `enable-ansi-support`: one function, uses `CONOUT$`, but MSRV 1.71 at 0.3.x
  (0.2.1 is 1.49), which is above spraypaint's MSRV.
- `anstream`: solves rendering fully, including the legacy-console fallback,
  but it is a stream wrapper; spraypaint returns styled values rather than
  owning the writer, so this changes the crate's shape, not just a dependency.
- Keeps `#![deny(unsafe_code)]` intact in spraypaint; the unsafe moves to a
  dependency.
- Adds a Windows-only transitive dependency and ties a 1.0 promise to another
  project's MSRV policy.
- Could be gated behind an optional feature, at the cost of the default build
  still not enabling VT.

### Option C: document it as the caller's job

- No code or dependency change; matches `owo-colors`, which pairs with
  `enable-ansi-support` in that crate's documentation.
- Callers who write through `anstream` or call into `crossterm` get VT enabled
  by those crates anyway (section 4).
- A plain `println!` user in a classic conhost window with the flag unset sees
  raw escape text, and spraypaint's detection currently reports `Basic16`
  there, so the documented promise would have to be explicit about that case.
- Detection could still be made more honest without enabling anything (for
  example by not assuming colour on a Windows console unless a known signal is
  present), but reading the console mode itself needs the same FFI as option A.

### Questions the decision will need answered

- Is "works in Windows Terminal and VS Code, best effort elsewhere" an
  acceptable 1.0 promise, given both enable VT by default via ConPTY?
- Should detection be per-stream (stdout and stderr separately)?
- Is under-reporting truecolour in classic conhost acceptable, or should
  successful VT enablement imply `TrueColor` as `crossterm` assumes?
- The unverified items above (first Windows release with the flag, shell
  behaviour toward child processes, ConEmu interaction, legacy-console mode)
  need a test on real Windows before any wording is promised.
