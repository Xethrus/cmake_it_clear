use crate::graph::{Node, NodeType, ProjectGraph};
use std::path::Path;

pub struct DirectoryAnalyzer;

impl DirectoryAnalyzer {
    pub fn parse(root_path: &Path) -> ProjectGraph {
        let mut graph = ProjectGraph::new();

        let root_name = root_path
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("project")
            .to_string();

        let root_node = Node::new(root_name.clone(), NodeType::Directory)
            .with_path(root_path.to_string_lossy().to_string());
        graph.add_node(root_node);
        graph.add_root(root_name.clone());

        // Important directories to look for
        let important_dirs = [
            "src", "lib", "include", "source", "app", "tests", "test", "bin",
            "docs", "examples", "scripts", "tools",
        ];

        if let Ok(entries) = std::fs::read_dir(root_path) {
            for entry in entries.filter_map(|e| e.ok()) {
                let path = entry.path();

                if path.is_dir() {
                    if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                        // Skip hidden directories
                        if name.starts_with('.') {
                            continue;
                        }

                        // Include if it's an important directory or has source files
                        if important_dirs.contains(&name) || Self::has_source_files(&path) {
                            let node = Node::new(name.to_string(), NodeType::Directory)
                                .with_path(path.to_string_lossy().to_string());
                            graph.add_node(node);
                            graph.add_dependency(&root_name, name);
                        }
                    }
                }
            }
        }

        graph
    }

    fn has_source_files(path: &Path) -> bool {
        let source_extensions = [
            "c", "cpp", "cc", "cxx", "h", "hpp", "hxx", "py", "js", "ts", "go", "rs", "java",
            "kt", "swift", "rb", "php", "cs",
        ];

        if let Ok(entries) = std::fs::read_dir(path) {
            for entry in entries.filter_map(|e| e.ok()) {
                if entry.path().is_file() {
                    if let Some(ext) = entry.path().extension().and_then(|e| e.to_str()) {
                        if source_extensions.contains(&ext) {
                            return true;
                        }
                    }
                }
            }
        }

        false
    }
}
