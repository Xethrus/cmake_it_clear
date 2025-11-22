use crate::graph::{Node, NodeType, ProjectGraph};
use regex::Regex;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

/// Analyzes source code to build dependency graph from imports/includes
/// Currently supports: C/C++ (full implementation)
/// Extensible for: Python, JavaScript, Rust, Go, Java, etc.
pub struct SourceAnalyzer {
    root_path: PathBuf,
    file_to_node: HashMap<PathBuf, String>,
}

impl SourceAnalyzer {
    pub fn new(root_path: &Path) -> Self {
        Self {
            root_path: root_path.to_path_buf(),
            file_to_node: HashMap::new(),
        }
    }

    pub fn parse(&mut self) -> ProjectGraph {
        let mut graph = ProjectGraph::new();

        let source_files = self.find_source_files();

        if source_files.is_empty() {
            return graph;
        }

        // Create nodes for each file
        for file_path in &source_files {
            let node_name = self.get_node_name(file_path);
            self.file_to_node.insert(file_path.clone(), node_name.clone());

            let node = Node::new(node_name, NodeType::Module)
                .with_path(file_path.to_string_lossy().to_string());
            graph.add_node(node);
        }

        // Analyze dependencies between files
        for file_path in &source_files {
            if let Ok(dependencies) = self.analyze_file_dependencies(file_path) {
                let from_node = self.file_to_node.get(file_path).unwrap().clone();

                for dep_path in dependencies {
                    if let Some(to_node) = self.file_to_node.get(&dep_path) {
                        graph.add_dependency(&from_node, to_node);
                    }
                }
            }
        }

        // Add root nodes (files with no incoming dependencies)
        let all_deps: std::collections::HashSet<_> = graph
            .nodes
            .values()
            .flat_map(|n| n.dependencies.iter().cloned())
            .collect();

        let root_candidates: Vec<_> = graph.nodes.keys().cloned().collect();
        for node_name in root_candidates {
            if !all_deps.contains(&node_name) {
                graph.add_root(node_name);
            }
        }

        graph
    }

    fn find_source_files(&self) -> Vec<PathBuf> {
        let mut files = Vec::new();

        // Source file extensions (prioritize C/C++ for now, extensible to others)
        let source_extensions = ["c", "cpp", "cc", "cxx", "h", "hpp", "hxx", "hh"];

        for entry in WalkDir::new(&self.root_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            let path = entry.path();

            // Skip build/generated directories
            if path.components().any(|c| {
                matches!(
                    c.as_os_str().to_str(),
                    Some("build" | "Build" | "BUILD" | ".git" | "CMakeFiles" | "out" | "dist")
                )
            }) {
                continue;
            }

            if path.is_file() {
                if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
                    if source_extensions.contains(&ext) {
                        files.push(path.to_path_buf());
                    }
                }
            }
        }

        files
    }

    fn get_node_name(&self, file_path: &Path) -> String {
        file_path
            .strip_prefix(&self.root_path)
            .unwrap_or(file_path)
            .to_string_lossy()
            .to_string()
    }

    fn analyze_file_dependencies(&self, file_path: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
        let ext = file_path.extension().and_then(|e| e.to_str()).unwrap_or("");

        match ext {
            "c" | "cpp" | "cc" | "cxx" | "h" | "hpp" | "hxx" | "hh" => {
                self.analyze_c_cpp(file_path)
            }
            // Future extensions can be added here:
            // "py" => self.analyze_python(file_path),
            // "js" | "ts" => self.analyze_javascript(file_path),
            // "rs" => self.analyze_rust(file_path),
            _ => Ok(Vec::new()),
        }
    }

    /// C/C++ analysis - parses #include directives
    fn analyze_c_cpp(&self, file_path: &Path) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
        let content = fs::read_to_string(file_path)?;
        let mut dependencies = Vec::new();

        // Match both local and system includes
        let re_local = Regex::new(r#"#include\s+"([^"]+)""#)?;
        let re_system = Regex::new(r#"#include\s+<([^>]+)>"#)?;

        let current_dir = file_path.parent().unwrap_or(file_path);

        // Process local includes (quoted)
        for caps in re_local.captures_iter(&content) {
            let include_file = &caps[1];
            if let Some(resolved) = self.resolve_include(include_file, current_dir) {
                dependencies.push(resolved);
            }
        }

        // Process system includes (angle brackets) - only if they're in our project
        for caps in re_system.captures_iter(&content) {
            let include_file = &caps[1];
            if let Some(resolved) = self.resolve_include(include_file, current_dir) {
                dependencies.push(resolved);
            }
        }

        Ok(dependencies)
    }

    fn resolve_include(&self, include_file: &str, current_dir: &Path) -> Option<PathBuf> {
        let candidates = vec![
            current_dir.join(include_file),
            self.root_path.join(include_file),
            self.root_path.join("include").join(include_file),
            self.root_path.join("src").join(include_file),
            self.root_path.join("inc").join(include_file),
        ];

        for candidate in candidates {
            if candidate.exists() && candidate.is_file() {
                return Some(candidate);
            }
        }

        None
    }

    /// Analyze a specific file for fan-in/fan-out analysis
    pub fn analyze_single_file(&mut self, file_path: &Path) -> Result<(Vec<PathBuf>, Vec<PathBuf>), Box<dyn std::error::Error>> {
        let graph = self.parse();
        let file_node = self.get_node_name(file_path);

        // Fan-out: files this file depends on
        let mut dependencies = Vec::new();
        if let Some(node) = graph.get_node(&file_node) {
            for dep_name in &node.dependencies {
                if let Some((path, _)) = self.file_to_node.iter().find(|(_, name)| *name == dep_name) {
                    dependencies.push(path.clone());
                }
            }
        }

        // Fan-in: files that depend on this file
        let mut dependents = Vec::new();
        for (node_name, node) in &graph.nodes {
            if node.dependencies.contains(&file_node) {
                if let Some((path, _)) = self.file_to_node.iter().find(|(_, name)| *name == node_name) {
                    dependents.push(path.clone());
                }
            }
        }

        Ok((dependencies, dependents))
    }
}

/// Calculate fan-in and fan-out metrics for all nodes
pub fn calculate_metrics(graph: &ProjectGraph) -> HashMap<String, (usize, usize)> {
    let mut metrics: HashMap<String, (usize, usize)> = HashMap::new();

    for node_name in graph.nodes.keys() {
        metrics.insert(node_name.clone(), (0, 0));
    }

    for (node_name, node) in &graph.nodes {
        let fan_out = node.dependencies.len();
        if let Some(entry) = metrics.get_mut(node_name) {
            entry.1 = fan_out;
        }

        for dep in &node.dependencies {
            if let Some(entry) = metrics.get_mut(dep) {
                entry.0 += 1;
            }
        }
    }

    metrics
}

/// Find files with coupling issues
pub fn find_problematic_files(metrics: &HashMap<String, (usize, usize)>) -> Vec<(String, usize, usize, &'static str)> {
    let mut problems = Vec::new();

    const HIGH_FAN_IN: usize = 10;
    const HIGH_FAN_OUT: usize = 15;
    const EXTREME_FAN_IN: usize = 20;
    const EXTREME_FAN_OUT: usize = 25;

    for (file, &(fan_in, fan_out)) in metrics {
        if fan_in >= EXTREME_FAN_IN {
            problems.push((file.clone(), fan_in, fan_out, "CRITICAL: Extreme fan-in (god file)"));
        } else if fan_in >= HIGH_FAN_IN {
            problems.push((file.clone(), fan_in, fan_out, "WARNING: High fan-in"));
        }

        if fan_out >= EXTREME_FAN_OUT {
            problems.push((file.clone(), fan_in, fan_out, "CRITICAL: Extreme fan-out (highly coupled)"));
        } else if fan_out >= HIGH_FAN_OUT {
            problems.push((file.clone(), fan_in, fan_out, "WARNING: High fan-out"));
        }
    }

    problems.sort_by(|a, b| {
        let a_severity = a.1.max(a.2);
        let b_severity = b.1.max(b.2);
        b_severity.cmp(&a_severity)
    });

    problems
}
