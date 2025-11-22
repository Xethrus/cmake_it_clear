# cmake_it_clear

A terminal-based project analyzer that visualizes dependencies and detects coupling issues in your codebase.

## Overview

`cmake_it_clear` is a CLI tool that helps you understand complex codebases by:

- **Visualizing project structure** - See dependencies as clear tree diagrams in your terminal
- **Detecting coupling issues** - Find files with too many dependencies (fan-in/fan-out problems)
- **Source-level analysis** - Analyze actual source code (C/C++) beyond just build systems
- **Understanding architecture** - Quickly grasp how a new project is organized

Perfect for when you're new to a codebase and need to understand what's going on.

## Features

### Analysis Modes

- **Build System Analysis** (default): Analyzes CMake, package.json, or directory structure
- **Source Code Analysis** (`--source`): Parses C/C++ `#include` directives to build dependency graphs
  - Currently supports C/C++ (extensible to Python, JavaScript, Rust, etc.)
  - Shows actual file-level dependencies
  - Detects circular dependencies and coupling issues

### Coupling Metrics

- **Fan-in**: How many files depend on this file (god files, highly reused components)
- **Fan-out**: How many files this file depends on (high coupling indicator)
- **Problematic file detection**: Automatically flags files exceeding healthy thresholds
- **Top files ranking**: See which files are most depended upon or most dependent

### Visualization

- **Beautiful terminal output**: Unicode box-drawing characters with colors
- **Tree-style diagrams**: Easy to understand hierarchical view
- **Multiple node types**: Executables, libraries, directories, external dependencies
- **File-specific analysis**: Deep dive into any single file's dependencies

## Installation

### From Source

```bash
git clone git@github.com:Xethrus/cmake_it_clear.git
cd cmake_it_clear
cargo build --release
sudo cp target/release/cmake_it_clear /usr/local/bin/
```

### Using Cargo

```bash
cargo install cmake_it_clear
```

## Usage

### Basic Build System Analysis

```bash
# Analyze current directory
cmake_it_clear

# Analyze specific project
cmake_it_clear /path/to/project
```

### Source Code Analysis (C/C++)

Analyzes `#include` directives to show file-level dependencies:

```bash
cmake_it_clear --source
```

### Show Coupling Metrics

Detect files with too many dependencies:

```bash
cmake_it_clear --source --metrics
```

Output:
```
============================================================
COUPLING METRICS
============================================================

⚠️  POTENTIAL ISSUES DETECTED:

  • WARNING: High fan-in
    File: include/core.h
    Fan-in: 15 | Fan-out: 3

  • CRITICAL: Extreme fan-out (highly coupled)
    File: src/main.cpp
    Fan-in: 2 | Fan-out: 28

Top 5 files by Fan-in (most depended upon):
  include/core.h - in:15 out:3
  include/utils.h - in:12 out:5
  ...
```

### Analyze a Specific File

Check fan-in/fan-out for a single file:

```bash
cmake_it_clear --file src/my_file.cpp
```

Output:
```
============================================================
FILE ANALYSIS
============================================================

File: /path/to/src/my_file.cpp

Fan-out (dependencies): 5
  This file includes:
    • include/header1.h
    • include/header2.h
    • src/helper.cpp
    • external/lib.h
    • core/base.h

Fan-in (dependents): 3
  Included by:
    • src/main.cpp
    • tests/test_my_file.cpp
    • src/module.cpp

✓ Coupling levels look reasonable
```

### Verbose Output

```bash
cmake_it_clear --verbose
```

## Examples

### CMake Project

```
Detected: CMake project

============================================================
PROJECT STRUCTURE
============================================================

Legend:
  ⚙️   executable
  📚  library
  📁  directory
  📦  external
  🔧  module

└── 📁 MyProject
    ├── ⚙️  MyApp
    │   └── 📚 MyLib
    └── 📚 MyLib
        └── 📦 Threads::Threads
```

### C/C++ Source Analysis

```bash
cmake_it_clear --source
```

```
Detected: Source-level analysis (C/C++)

└── 🔧 src/main.cpp
    ├── 🔧 include/app.h
    │   ├── 🔧 include/core.h
    │   └── 🔧 include/utils.h
    └── 🔧 src/config.cpp
        └── 🔧 include/config.h
```

### Node.js Project

```
Detected: Node.js project

└── 🔧 my-app
    ├── 📦 express
    ├── 📦 react
    └── 📦 typescript
```

## Supported Project Types

### Build Systems (Default Mode)

#### CMake Projects
Parses `CMakeLists.txt`:
- `project()` - Project name
- `add_executable()` - Executables
- `add_library()` - Libraries
- `target_link_libraries()` - Dependencies
- `add_subdirectory()` - Subdirectories
- `find_package()` - External packages

#### Node.js Projects
Parses `package.json`:
- Project name
- dependencies
- devDependencies

#### Generic Projects
Fallback directory analysis:
- Important directories (src, lib, include, tests, etc.)
- Presence of source files

### Source Code Analysis (`--source`)

#### C/C++ (Full Support)
- Parses `#include "local.h"` and `#include <system.h>`
- Resolves includes relative to:
  - Current file directory
  - Project root
  - Common include paths (include/, src/, etc.)
- Detects circular dependencies
- Calculates fan-in/fan-out metrics

#### Future Language Support (Extensible)
The architecture supports adding:
- Python (`import`, `from ... import`)
- JavaScript/TypeScript (`import`/`require`)
- Rust (`mod`, `use`)
- Go (`import`)
- Java (`import`)

## Metrics & Thresholds

### Fan-in (Dependents)
- **Normal**: 0-10 files depend on this
- **High**: 10-20 files (WARNING)
- **Extreme**: 20+ files (CRITICAL - possible god file)

### Fan-out (Dependencies)
- **Normal**: 0-15 dependencies
- **High**: 15-25 dependencies (WARNING - high coupling)
- **Extreme**: 25+ dependencies (CRITICAL - refactor recommended)

## Command Reference

```
Usage: cmake_it_clear [OPTIONS] [PATH]

Arguments:
  [PATH]  Path to project root directory [default: .]

Options:
  -s, --source       Analyze source code (C/C++) instead of build system
  -m, --metrics      Show coupling metrics and problematic files
  -f, --file <FILE>  Analyze specific file's fan-in/fan-out
  -v, --verbose      Show verbose output
  -h, --help         Print help
  -V, --version      Print version
```

## Use Cases

### Onboarding to a New Codebase
```bash
# Quick overview
cmake_it_clear

# Deep dive into source structure
cmake_it_clear --source

# Find potential problem areas
cmake_it_clear --source --metrics
```

### Refactoring Guidance
```bash
# Find highly coupled files
cmake_it_clear --source --metrics

# Check a specific file before refactoring
cmake_it_clear --file src/problematic_file.cpp
```

### Code Review
```bash
# Check if new file has reasonable dependencies
cmake_it_clear --file src/new_feature.cpp

# Verify project structure after changes
cmake_it_clear --source
```

### Architecture Analysis
```bash
# See how modules connect
cmake_it_clear

# Find god files that need splitting
cmake_it_clear --source --metrics
```

## How It Works

1. **Detection**: Scans for build files or source code
2. **Parsing**: Extracts dependencies using regex/JSON parsing
3. **Graph Building**: Creates directed graph of dependencies
4. **Analysis**: Calculates metrics (fan-in/fan-out)
5. **Rendering**: Displays tree in terminal with colors

## Development

### Building

```bash
cargo build
```

### Running Tests

```bash
cargo test
```

### Running on a Sample Project

```bash
cargo run -- /path/to/sample/project --source --metrics
```

## Contributing

Contributions welcome! Areas for improvement:

- **Language support**: Add parsers for Python, JavaScript, Rust, Go, Java
- **Build systems**: Add Gradle, Maven, Makefile, Meson
- **Metrics**: Add cyclomatic complexity, module cohesion
- **Visualization**: Interactive mode, export to GraphViz/Mermaid
- **Performance**: Parallel parsing for large codebases

## Architecture

See [DESIGN.md](DESIGN.md) for detailed architecture documentation.

## License

MIT

## Author

Xethrus - [https://github.com/Xethrus](https://github.com/Xethrus)

## Acknowledgments

- Built with [Rust](https://www.rust-lang.org/)
- CLI parsing: [clap](https://github.com/clap-rs/clap)
- Terminal colors: [colored](https://github.com/mackwic/colored)
- Regex: [regex](https://github.com/rust-lang/regex)
- File walking: [walkdir](https://github.com/BurntSushi/walkdir)
