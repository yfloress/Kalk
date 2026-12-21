<div align="center">

<img src="./packaging/linux/kalk.svg" alt="Kalk" width="120" height="120" />

<h1>KALK</h1>

**Am I going to pass? And what grade do I need?**<br>
Your whole semester in the terminal.

[![Español](https://img.shields.io/badge/README-Español-blue?style=flat-square)](README.md)
[![Rust](https://img.shields.io/badge/Made_with-Rust-orange?style=flat-square&logo=rust)](https://www.rust-lang.org/)
[![License](https://img.shields.io/badge/License-AGPL_v3-blue?style=flat-square)](LICENSE)

![Kalk: spinning through courses, entering the grade that secures one, and simulating another](assets/demo_en.gif)

</div>

Describe how each course is graded and Kalk tells you, in big digits, the grade
you need on what is left. No spreadsheets, no account, no mouse.

- **It tells you where to start.** Home sorts your courses from the hardest to
  pass to the safest.
- **It understands real rules.** Weighted categories, dropped grades, minimums,
  caps, attendance and global exams.
- **It does not flatter you.** Ungraded work counts as zero: you see your floor,
  next to the ceiling you can still reach.
- **What if I get a 70?** Simulate grades without saving anything.
- **It nearly fills itself in.** Hand the syllabus to any AI and review every
  rule before importing it.
- **Your grades are yours.** They stay on your computer, in plain JSON, with a
  one-file backup.

## Install

On **Linux** (x86_64), with nothing else to install:

```bash
curl -fL https://github.com/yfloress/Kalk/releases/latest/download/kalk-linux-x86_64.tar.gz | tar xz
cd kalk-linux-x86_64
./install.sh --user
```

On a **Mac with an Apple chip** it is the same, with `kalk-macos-aarch64` in
place of `kalk-linux-x86_64`.

On other machines, or to build it yourself, you need
[Git](https://git-scm.com/) and [Rust](https://rustup.rs/) 1.89 or newer:

```bash
git clone https://github.com/yfloress/Kalk.git
cd Kalk
./install.sh --user
```

Then run `kalk`. The [installation guide](docs/INSTALL.md) covers each system,
the optional icons and how to uninstall.

## First steps

1. Press `n` to create a course: from a template, from scratch or with AI.
2. Go in with `l`. The cursor lands on the next evaluation without a grade.
3. Type the grade, say `72`, and press `Enter`.

| Key | Does |
|-----|------|
| `j` / `k` | Down, up |
| `l` / `h` | Into the course, back; from the courses, `h` goes Home |
| `0`-`9` | Type the grade of the selected evaluation |
| `n` / `c` | New evaluation (or course), new category |
| `Enter` / `d` | Edit, delete |
| `s` | Simulate; `s` again puts everything back |
| `Ctrl+Z` | Undo |
| `/` | Search |
| `?` | Every shortcut |

## Reading the screen

| You see | It means |
|---------|----------|
| Big number | The grade you need; with nothing left to ask for, the one you have |
| `┃` and `┿` | Where passing starts |
| `◇` | The grade to aim for on a pending evaluation |
| `{^,^}` | Secured: you pass even with zeros on what is left |
| `{o,o}` `{O,o}` `{O,O}` | On track, demanding, very hard or up to the global exam |
| `{x,x}` | Out of reach |
| `{-,-}` | No grades yet |

## Questions

**Does it work with other grading scales?** Not directly yet: Kalk works from 0
to 100, passes at 55 by default and rounds up from 0.5. The AI import converts
the grades in a syllabus to that scale.

**Can I share a course with my classmates?** Yes. In the list of courses, `e`
saves its structure to a file, without your grades, ready to import.

**How do I move to another computer?** On Home, `e` exports everything to a file
and `i` imports it.

**What if the animations bother me?** Turn them off in Settings, with `S`.

## Contributing

Bugs and ideas go in [Issues](https://github.com/yfloress/Kalk/issues). To write
code, `nix develop` sets up the toolchain and [`AGENTS.md`](AGENTS.md) covers
the architecture and conventions.

## License

[AGPL-3.0-or-later](LICENSE).
