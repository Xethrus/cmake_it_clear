use crate::graph::{Node, NodeType, ProjectGraph};
use serde::Deserialize;
use std::fs;
use std::path::Path;

#[derive(Deserialize)]
struct PackageJson {
    name: Option<String>,
    dependencies: Option<std::collections::HashMap<String, String>>,
    #[serde(rename = "devDependencies")]
    dev_dependencies: Option<std::collections::HashMap<String, String>>,
}

pub struct NodeJsParser;

impl NodeJsParser {
    pub fn parse(root_path: &Path) -> Option<ProjectGraph> {
        let package_json = root_path.join("package.json");

        if !package_json.exists() {
            return None;
        }

        let mut graph = ProjectGraph::new();

        if let Err(e) = Self::parse_package_json(&package_json, &mut graph) {
            eprintln!("Warning: Error parsing package.json: {}", e);
            return None;
        }

        Some(graph)
    }

    fn parse_package_json(
        file_path: &Path,
        graph: &mut ProjectGraph,
    ) -> Result<(), Box<dyn std::error::Error>> {
        let content = fs::read_to_string(file_path)?;
        let package: PackageJson = serde_json::from_str(&content)?;

        let project_name = package.name.unwrap_or_else(|| "unknown".to_string());

        let main_node = Node::new(project_name.clone(), NodeType::Module)
            .with_path(file_path.parent().unwrap_or(file_path).to_string_lossy().to_string());
        graph.add_node(main_node);
        graph.add_root(project_name.clone());

        // Add dependencies
        if let Some(deps) = package.dependencies {
            for dep_name in deps.keys() {
                let dep_node = Node::new(dep_name.clone(), NodeType::External);
                graph.add_node(dep_node);
                graph.add_dependency(&project_name, dep_name);
            }
        }

        // Add dev dependencies
        if let Some(dev_deps) = package.dev_dependencies {
            for dep_name in dev_deps.keys() {
                if !graph.nodes.contains_key(dep_name) {
                    let dep_node = Node::new(dep_name.clone(), NodeType::External);
                    graph.add_node(dep_node);
                }
                graph.add_dependency(&project_name, dep_name);
            }
        }

        Ok(())
    }
}
