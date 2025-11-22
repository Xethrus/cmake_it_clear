pub mod cmake;
pub mod nodejs;
pub mod directory;
pub mod source_analyzer;

use crate::graph::ProjectGraph;
use std::path::Path;

pub enum AnalysisMode {
    BuildSystem,  // Analyze build files (CMake, package.json, etc.)
    SourceCode,   // Analyze source code dependencies (currently: C/C++)
}

pub fn analyze_project(root_path: &Path, mode: AnalysisMode) -> (ProjectGraph, &'static str) {
    match mode {
        AnalysisMode::SourceCode => {
            let mut analyzer = source_analyzer::SourceAnalyzer::new(root_path);
            let graph = analyzer.parse();
            if graph.nodes.is_empty() {
                (graph, "No source files found")
            } else {
                (graph, "Source-level analysis (C/C++)")
            }
        }
        AnalysisMode::BuildSystem => {
            // Try CMake
            if let Some(graph) = cmake::CMakeParser::parse(root_path) {
                return (graph, "CMake project");
            }

            // Try Node.js
            if let Some(graph) = nodejs::NodeJsParser::parse(root_path) {
                return (graph, "Node.js project");
            }

            // Fallback to directory analysis
            let graph = directory::DirectoryAnalyzer::parse(root_path);
            (graph, "Generic directory structure")
        }
    }
}
