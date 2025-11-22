use crate::graph::{Node, NodeType, ProjectGraph};
use regex::Regex;
use std::fs;
use std::path::Path;
use walkdir::WalkDir;

pub struct CMakeParser;

impl CMakeParser {
    pub fn parse(root_path: &Path) -> Option<ProjectGraph> {
        let mut graph = ProjectGraph::new();
        let mut found_cmake = false;

        // Find all CMakeLists.txt files
        for entry in WalkDir::new(root_path)
            .follow_links(true)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if entry.file_name() == "CMakeLists.txt" {
                found_cmake = true;
                if let Err(e) = Self::parse_file(entry.path(), &mut graph) {
                    eprintln!("Warning: Error parsing {:?}: {}", entry.path(), e);
                }
            }
        }

        if found_cmake {
            Some(graph)
        } else {
            None
        }
    }

    fn parse_file(file_path: &Path, graph: &mut ProjectGraph) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(file_path)?;

        // Remove comments
        let re_comment = Regex::new(r"#.*$")?;
        let content = re_comment.replace_all(&content, "");

        // Parse project name
        let re_project = Regex::new(r"(?i)project\s*\(\s*(\w+)")?;
        if let Some(caps) = re_project.captures(&content) {
            let project_name = caps[1].to_string();
            graph.add_root(project_name.clone());
            let node = Node::new(project_name, NodeType::Directory)
                .with_path(file_path.parent().unwrap_or(file_path).to_string_lossy().to_string());
            graph.add_node(node);
        }

        // Parse add_executable
        let re_executable = Regex::new(r"(?i)add_executable\s*\(\s*(\w+)")?;
        for caps in re_executable.captures_iter(&content) {
            let target = caps[1].to_string();
            let node = Node::new(target, NodeType::Executable)
                .with_path(file_path.parent().unwrap_or(file_path).to_string_lossy().to_string());
            graph.add_node(node);
        }

        // Parse add_library
        let re_library = Regex::new(r"(?i)add_library\s*\(\s*(\w+)")?;
        for caps in re_library.captures_iter(&content) {
            let target = caps[1].to_string();
            let node = Node::new(target, NodeType::Library)
                .with_path(file_path.parent().unwrap_or(file_path).to_string_lossy().to_string());
            graph.add_node(node);
        }

        // Parse target_link_libraries
        let re_link = Regex::new(r"(?i)target_link_libraries\s*\(\s*(\w+)\s+([^)]+)\)")?;
        for caps in re_link.captures_iter(&content) {
            let target = caps[1].to_string();
            let deps_str = &caps[2];

            // Extract dependency names (skip keywords)
            let re_deps = Regex::new(r"\b(\w+)\b")?;
            let keywords = ["PUBLIC", "PRIVATE", "INTERFACE"];

            for dep_caps in re_deps.captures_iter(deps_str) {
                let dep = dep_caps[1].to_string();
                if !keywords.contains(&dep.as_str()) {
                    graph.add_dependency(&target, &dep);

                    // Add external dependency if not in graph
                    if !graph.nodes.contains_key(&dep) {
                        let ext_node = Node::new(dep.clone(), NodeType::External);
                        graph.add_node(ext_node);
                    }
                }
            }
        }

        // Parse add_subdirectory
        let re_subdir = Regex::new(r"(?i)add_subdirectory\s*\(\s*([^)]+)\)")?;
        for caps in re_subdir.captures_iter(&content) {
            let subdir = caps[1].trim().to_string();
            let subdir_path = file_path
                .parent()
                .unwrap_or(file_path)
                .join(&subdir);

            let node = Node::new(subdir.clone(), NodeType::Directory)
                .with_path(subdir_path.to_string_lossy().to_string());
            graph.add_node(node);
        }

        // Parse find_package
        let re_find = Regex::new(r"(?i)find_package\s*\(\s*(\w+)")?;
        for caps in re_find.captures_iter(&content) {
            let package = caps[1].to_string();
            if !graph.nodes.contains_key(&package) {
                let ext_node = Node::new(package, NodeType::External);
                graph.add_node(ext_node);
            }
        }

        Ok(())
    }
}
