# Design Documentation

## Architecture Overview

`cmake_it_clear` follows a modular, pipeline-based architecture:

```
┌─────────────┐
│    main     │ - CLI argument parsing
└──────┬──────┘
       │
       v
┌─────────────┐
│   parsers   │ - Project type detection & parsing
└──────┬──────┘
       │
       v
┌─────────────┐
│    graph    │ - Dependency graph representation
└──────┬──────┘
       │
       v
┌─────────────┐
│  renderer   │ - Terminal visualization
└─────────────┘
```

## Module Breakdown

### 1. Main (`main.rs`)

**Purpose**: CLI entry point and orchestration

**Responsibilities**:
- Parse command-line arguments using `clap`
- Validate input paths
- Coordinate the analysis pipeline
- Handle errors gracefully

**Key Functions**:
- `main()`: Entry point that orchestrates the entire flow

**Dependencies**:
- `clap` for argument parsing
- `parsers` module for project analysis
- `renderer` module for output

---

### 2. Graph Module (`graph.rs`)

**Purpose**: Core data structures for representing project dependencies

**Key Types**:

#### `NodeType` (enum)
Represents the type of a project component:
- `Executable`: Compiled binary targets
- `Library`: Static/shared libraries
- `Directory`: Subdirectories in the project
- `External`: External dependencies (packages, libraries)
- `Module`: Language-specific modules (e.g., npm packages)

Each type has associated:
- `symbol()`: Unicode emoji for visual representation
- `name()`: String name for the type

#### `Node` (struct)
Represents a single component in the project:
```rust
pub struct Node {
    pub name: String,              // Component name
    pub node_type: NodeType,       // Type of component
    pub path: Option<String>,      // File system path (if applicable)
    pub dependencies: HashSet<String>,  // Dependencies (edges)
}
```

**Methods**:
- `new()`: Create a new node
- `with_path()`: Builder pattern to add path
- `add_dependency()`: Add an edge to another node

#### `ProjectGraph` (struct)
The main graph structure:
```rust
pub struct ProjectGraph {
    pub nodes: HashMap<String, Node>,  // All nodes indexed by name
    pub root_nodes: HashSet<String>,   // Entry points (top-level components)
}
```

**Methods**:
- `new()`: Create empty graph
- `add_node()`: Insert a node
- `add_dependency()`: Create an edge between nodes
- `get_node()`: Retrieve a node by name
- `add_root()`: Mark a node as a root
- `merge()`: Combine two graphs (currently unused)

**Design Decisions**:
- Used `HashMap` for O(1) node lookup
- `HashSet` for dependencies prevents duplicates
- Separate tracking of root nodes for rendering starting points

---

### 3. Parsers Module (`parsers/`)

**Purpose**: Extract project structure from various build systems

#### Module Structure (`parsers/mod.rs`)

Exports all parsers and provides the main analysis function:

```rust
pub fn analyze_project(root_path: &Path) -> (ProjectGraph, &'static str)
```

**Algorithm**:
1. Try CMake parser first
2. If no CMakeLists.txt found, try Node.js parser
3. If no package.json found, fall back to generic directory analyzer
4. Return the graph and detected project type

#### CMake Parser (`parsers/cmake.rs`)

**Purpose**: Parse CMakeLists.txt files

**Strategy**:
- Uses `walkdir` to find all CMakeLists.txt files recursively
- Uses regex patterns to extract build system commands
- Handles multi-file CMake projects

**Parsed Commands**:
1. `project(NAME)` - Project name → root node
2. `add_executable(target)` - Creates executable node
3. `add_library(target)` - Creates library node
4. `target_link_libraries(target deps...)` - Creates dependency edges
5. `add_subdirectory(dir)` - Creates directory node
6. `find_package(pkg)` - Creates external dependency node

**Implementation Details**:
- Comments are stripped before parsing: `#.*$`
- Case-insensitive matching: `(?i)` regex flag
- Skips CMake keywords (PUBLIC, PRIVATE, INTERFACE) when parsing dependencies

**Example Regex Patterns**:
```rust
// Match: add_executable(MyApp src/main.cpp)
let re_executable = Regex::new(r"(?i)add_executable\s*\(\s*(\w+)")?;

// Match: target_link_libraries(MyApp PUBLIC MyLib)
let re_link = Regex::new(r"(?i)target_link_libraries\s*\(\s*(\w+)\s+([^)]+)\)")?;
```

**Error Handling**:
- File read errors are logged but don't stop parsing
- Regex errors propagate up
- Invalid CMake syntax is silently ignored

#### Node.js Parser (`parsers/nodejs.rs`)

**Purpose**: Parse package.json files

**Strategy**:
- Uses `serde_json` for robust JSON parsing
- Only processes top-level package.json (not in node_modules)

**Parsed Fields**:
```json
{
  "name": "project-name",
  "dependencies": { "dep1": "^1.0.0" },
  "devDependencies": { "dep2": "^2.0.0" }
}
```

**Graph Construction**:
1. Create module node for the project
2. Create external nodes for each dependency
3. Create edges from project to all dependencies

**Design Decisions**:
- Treats all dependencies equally (doesn't distinguish dev vs. regular)
- Uses package name as node identifier
- Ignores version information (focuses on relationships)

#### Directory Analyzer (`parsers/directory.rs`)

**Purpose**: Fallback analyzer for unknown project types

**Strategy**:
- Creates minimal graph based on directory structure
- Identifies "important" directories

**Important Directories**:
```rust
["src", "lib", "include", "source", "app", "tests",
 "test", "bin", "docs", "examples", "scripts", "tools"]
```

**Inclusion Criteria**:
A subdirectory is included if:
1. It's in the important directories list, OR
2. It contains source files (see below)

**Source File Detection**:
Checks for files with these extensions:
```rust
[".c", ".cpp", ".cc", ".cxx", ".h", ".hpp", ".hxx",
 ".py", ".js", ".ts", ".go", ".rs", ".java",
 ".kt", ".swift", ".rb", ".php", ".cs"]
```

**Graph Construction**:
1. Create root node for project directory
2. Create directory nodes for each important subdirectory
3. Create edges from root to subdirectories

**Limitations**:
- Only analyzes one level deep
- Doesn't detect dependencies between directories
- Best for getting a quick overview

---

### 4. Renderer Module (`renderer.rs`)

**Purpose**: Visualize the graph in the terminal

**Key Type**:

#### `TerminalRenderer`
```rust
pub struct TerminalRenderer {
    graph: ProjectGraph,
}
```

**Main Method**: `render()`

**Rendering Algorithm**:

1. **Header Section**:
   ```
   ============================================================
   PROJECT STRUCTURE
   ============================================================
   ```

2. **Legend Section**:
   - Shows all node types with their symbols

3. **Tree Rendering**:
   - Start from root nodes (sorted alphabetically)
   - Recursively render each node and its dependencies
   - Track visited nodes to avoid cycles

4. **Orphan Handling**:
   - Nodes not reachable from roots are shown separately

**Tree Rendering Logic** (`render_tree()`):

Uses a depth-first traversal with visual prefix tracking:

```
└── 📁 RootProject
    ├── ⚙️  AppTarget
    │   └── 📚 LibraryA
    └── 📚 LibraryB
        └── 📦 ExternalDep
```

**Algorithm**:
```rust
fn render_tree(node_name, prefix, visited, is_last) {
    1. Check if already visited (avoid cycles/duplicates)
    2. Mark as visited
    3. Print current node with appropriate connector:
       - "└──" if last child
       - "├──" if not last child
    4. For each dependency:
       - Calculate new prefix:
         - If last: "    " (4 spaces)
         - If not: "│   " (vertical bar + 3 spaces)
       - Recursively render dependency
}
```

**Visual Components**:

**Box-Drawing Characters**:
- `└──`: Last child connector
- `├──`: Middle child connector
- `│`: Vertical continuation line
- (Spaces for indentation)

**Color Scheme** (using `colored` crate):
- Executables: Bright green, bold
- Libraries: Bright yellow
- Directories: Bright blue
- External dependencies: Bright magenta
- Modules: Bright cyan
- Header/legend: Bright cyan, bold/dimmed

**Design Decisions**:
- Sorted output for consistency
- Cycle detection prevents infinite loops
- Orphan section catches misconfigured projects
- Color helps quick visual scanning

---

## Data Flow

### Complete Pipeline

```
1. User runs: cmake_it_clear /path/to/project
   ↓
2. main.rs validates path and calls parsers::analyze_project()
   ↓
3. analyze_project() tries parsers in order:
   - CMakeParser::parse()     [if CMakeLists.txt found]
   - NodeJsParser::parse()    [if package.json found]
   - DirectoryAnalyzer::parse() [fallback]
   ↓
4. Parser builds ProjectGraph:
   - Creates Nodes
   - Adds to graph.nodes HashMap
   - Records dependencies (edges)
   - Marks root nodes
   ↓
5. Graph returned to main
   ↓
6. TerminalRenderer created with graph
   ↓
7. renderer.render() generates output:
   - Prints legend
   - Traverses from roots
   - Formats with colors and box chars
   ↓
8. Output displayed to user
```

### Example: CMake Project

Input: Project with this CMakeLists.txt:
```cmake
project(MyProject)
add_executable(MyApp main.cpp)
add_library(MyLib lib.cpp)
target_link_libraries(MyApp MyLib)
find_package(Threads)
target_link_libraries(MyLib Threads::Threads)
```

Graph Construction:
```
Nodes:
  "MyProject" -> Node { type: Directory, deps: {} }
  "MyApp" -> Node { type: Executable, deps: {"MyLib"} }
  "MyLib" -> Node { type: Library, deps: {"Threads::Threads"} }
  "Threads" -> Node { type: External, deps: {} }
  "Threads::Threads" -> Node { type: External, deps: {} }

Root Nodes:
  {"MyProject"}
```

Terminal Output:
```
└── 📁 MyProject
    ├── ⚙️  MyApp
    │   └── 📚 MyLib
    │       └── 📦 Threads::Threads
    └── 📚 MyLib
        └── 📦 Threads::Threads

Other components:
└── 📦 Threads
```

---

## Design Patterns

### 1. Strategy Pattern
Different parsers implement the same conceptual interface (though not a formal trait in this version):
```rust
impl Parser {
    pub fn parse(root_path: &Path) -> Option<ProjectGraph>
}
```

### 2. Builder Pattern
Node construction:
```rust
let node = Node::new(name, node_type)
    .with_path(path);
```

### 3. Visitor Pattern (Implicit)
The renderer traverses the graph structure without modifying it.

### 4. Graph Data Structure
Classic directed graph with:
- Nodes (HashMap for vertices)
- Edges (stored as dependencies within nodes)
- Roots (entry points for traversal)

---

## Performance Considerations

### Time Complexity

| Operation | Complexity | Notes |
|-----------|-----------|-------|
| Add node | O(1) | HashMap insert |
| Add dependency | O(1) | HashSet insert |
| Find node | O(1) | HashMap lookup |
| Render tree | O(V + E) | DFS traversal, V=nodes, E=edges |
| Parse CMake | O(n \* m) | n=files, m=avg file size |

### Space Complexity

| Structure | Complexity | Notes |
|-----------|-----------|-------|
| Graph | O(V + E) | Stores all nodes and edges |
| Visited set | O(V) | Tracks rendered nodes |
| Parser regex | O(1) | Compiled once, reused |

### Optimizations

1. **Regex Compilation**: Regex patterns compiled once, reused across files
2. **HashMap/HashSet**: O(1) lookups and insertions
3. **Early Return**: Parsers return `Option<Graph>` to skip unnecessary work
4. **Lazy Traversal**: Only visits reachable nodes during rendering

---

## Error Handling Strategy

### Philosophy
- **Graceful degradation**: Parse what we can, skip what we can't
- **User-friendly errors**: Clear messages for user-facing errors
- **Silent on non-critical**: Warnings to stderr, don't stop execution

### Error Types

1. **Critical Errors** (exit with code 1):
   - Invalid path provided
   - Path is not a directory
   - Shown with `eprintln!` and `std::process::exit(1)`

2. **Warnings** (logged but continue):
   - Failed to parse a specific CMakeLists.txt
   - Failed to parse package.json
   - Shown with `eprintln!`

3. **Ignored**:
   - Invalid regex in source files
   - Inaccessible subdirectories
   - Silently skipped

---

## Extension Points

### Adding a New Parser

1. Create `src/parsers/myparser.rs`
2. Implement parsing logic:
   ```rust
   pub struct MyParser;

   impl MyParser {
       pub fn parse(root_path: &Path) -> Option<ProjectGraph> {
           // Detection logic
           // Parsing logic
           // Graph construction
       }
   }
   ```
3. Add to `src/parsers/mod.rs`:
   ```rust
   pub mod myparser;
   ```
4. Update `analyze_project()`:
   ```rust
   // Try MyParser
   if let Some(graph) = myparser::MyParser::parse(root_path) {
       return (graph, "My project type");
   }
   ```

### Adding New Node Types

1. Add variant to `NodeType` enum in `graph.rs`:
   ```rust
   pub enum NodeType {
       // ... existing
       NewType,
   }
   ```
2. Update `symbol()` and `name()` methods
3. Update renderer color scheme in `renderer.rs`

### Adding Export Formats

Create a new trait:
```rust
trait GraphExporter {
    fn export(&self, graph: &ProjectGraph) -> String;
}

struct JsonExporter;
struct DotExporter;  // For Graphviz
struct MermaidExporter;
```

---

## Testing Strategy

### Unit Tests (Future Work)

Recommended test coverage:

1. **Graph Module**:
   - Node creation
   - Dependency addition
   - Graph merging

2. **Parsers**:
   - Parse valid CMakeLists.txt
   - Handle malformed CMake
   - Parse package.json
   - Directory analyzer edge cases

3. **Renderer**:
   - Cycle detection
   - Orphan handling
   - Correct tree structure

### Integration Tests

Test on real projects:
```bash
cargo test -- --ignored
```

Example test:
```rust
#[test]
#[ignore]
fn test_analyze_real_cmake_project() {
    let graph = analyze_project("/path/to/real/project");
    assert!(!graph.nodes.is_empty());
}
```

---

## Future Improvements

### Planned Features
1. **More parsers**: Gradle, Maven, Cargo.toml, Makefile, Meson
2. **Filtering**: `--only-executables`, `--max-depth=2`
3. **Export formats**: JSON, DOT, Mermaid, SVG
4. **Interactive mode**: Navigate graph with keyboard
5. **Configuration file**: `.cmakeitclear.toml` for per-project settings

### Performance Improvements
1. **Parallel parsing**: Parse multiple CMakeLists.txt concurrently
2. **Caching**: Cache parsed results
3. **Streaming**: Render while parsing for large projects

### Code Quality
1. **Trait abstraction**: Formal `Parser` trait
2. **Error types**: Custom error types instead of `Box<dyn Error>`
3. **Testing**: Comprehensive unit and integration tests
4. **Documentation**: rustdoc for all public APIs

---

## Dependencies Rationale

| Crate | Version | Purpose | Alternatives Considered |
|-------|---------|---------|------------------------|
| `clap` | 4.5 | CLI parsing with derive macros | structopt (merged into clap) |
| `serde` | 1.0 | Serialization framework | manual JSON parsing |
| `serde_json` | 1.0 | JSON parsing for package.json | json crate |
| `regex` | 1.10 | Pattern matching in build files | manual string parsing |
| `walkdir` | 2.5 | Recursive directory traversal | std::fs (more verbose) |
| `colored` | 2.1 | Terminal colors | crossterm (heavier), ansi_term (unmaintained) |

---

## File Structure

```
cmake_it_clear/
├── Cargo.toml              # Project manifest
├── Cargo.lock              # Dependency lock file
├── README.md               # User documentation
├── DESIGN.md               # This file
├── .gitignore              # Git ignore rules
└── src/
    ├── main.rs             # CLI entry point
    ├── graph.rs            # Graph data structures
    ├── renderer.rs         # Terminal visualization
    └── parsers/
        ├── mod.rs          # Parser orchestration
        ├── cmake.rs        # CMake parser
        ├── nodejs.rs       # Node.js parser
        └── directory.rs    # Generic analyzer
```

---

## Changelog

### v0.1.0 (Initial Release)
- CMake project parsing
- Node.js project parsing
- Generic directory analysis
- Terminal tree visualization
- Color-coded output
- Basic CLI with clap
