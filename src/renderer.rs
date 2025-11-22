use crate::graph::{NodeType, ProjectGraph};
use colored::*;
use std::collections::HashSet;

pub struct TerminalRenderer {
    graph: ProjectGraph,
}

impl TerminalRenderer {
    pub fn new(graph: ProjectGraph) -> Self {
        Self { graph }
    }

    pub fn render(&self) {
        if self.graph.nodes.is_empty() {
            println!("No project structure found.");
            return;
        }

        println!();
        println!("{}", "=".repeat(60).bright_cyan());
        println!("{}", "PROJECT STRUCTURE".bright_cyan().bold());
        println!("{}", "=".repeat(60).bright_cyan());
        println!();

        // Show legend
        println!("{}", "Legend:".bold());
        for node_type in [
            NodeType::Executable,
            NodeType::Library,
            NodeType::Directory,
            NodeType::External,
            NodeType::Module,
        ] {
            println!(
                "  {}  {}",
                node_type.symbol(),
                node_type.name().dimmed()
            );
        }
        println!();

        // Render from root nodes
        let mut visited = HashSet::new();
        let mut roots: Vec<_> = self.graph.root_nodes.iter().collect();
        roots.sort();

        for root in roots {
            if self.graph.nodes.contains_key(root) {
                self.render_tree(root, "", &mut visited, true);
            }
        }

        // Render orphaned nodes
        let orphaned: Vec<_> = self
            .graph
            .nodes
            .keys()
            .filter(|k| !visited.contains(*k))
            .collect();

        if !orphaned.is_empty() {
            println!();
            println!("{}", "Other components:".bold());
            for node_name in orphaned {
                self.render_tree(node_name, "", &mut visited, true);
            }
        }

        println!();
    }

    fn render_tree(
        &self,
        node_name: &str,
        prefix: &str,
        visited: &mut HashSet<String>,
        is_last: bool,
    ) {
        if visited.contains(node_name) {
            return;
        }

        visited.insert(node_name.to_string());

        let node = match self.graph.get_node(node_name) {
            Some(n) => n,
            None => return,
        };

        // Print current node
        let connector = if is_last { "└──" } else { "├──" };

        let symbol = node.node_type.symbol();
        let name_colored = match node.node_type {
            NodeType::Executable => node_name.bright_green().bold(),
            NodeType::Library => node_name.bright_yellow(),
            NodeType::Directory => node_name.bright_blue(),
            NodeType::External => node_name.bright_magenta(),
            NodeType::Module => node_name.bright_cyan(),
        };

        println!("{}{} {} {}", prefix, connector, symbol, name_colored);

        // Print dependencies
        if !node.dependencies.is_empty() {
            let mut deps: Vec<_> = node.dependencies.iter().collect();
            deps.sort();

            let new_prefix = format!("{}{}   ", prefix, if is_last { " " } else { "│" });

            for (i, dep) in deps.iter().enumerate() {
                let is_dep_last = i == deps.len() - 1;
                self.render_tree(dep, &new_prefix, visited, is_dep_last);
            }
        }
    }
}
