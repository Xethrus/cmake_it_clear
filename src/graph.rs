use std::collections::{HashMap, HashSet};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum NodeType {
    Executable,
    Library,
    Directory,
    External,
    Module,
}

impl NodeType {
    pub fn symbol(&self) -> &'static str {
        match self {
            NodeType::Executable => "⚙️ ",
            NodeType::Library => "📚",
            NodeType::Directory => "📁",
            NodeType::External => "📦",
            NodeType::Module => "🔧",
        }
    }

    pub fn name(&self) -> &'static str {
        match self {
            NodeType::Executable => "executable",
            NodeType::Library => "library",
            NodeType::Directory => "directory",
            NodeType::External => "external",
            NodeType::Module => "module",
        }
    }
}

#[derive(Debug, Clone)]
pub struct Node {
    pub name: String,
    pub node_type: NodeType,
    pub path: Option<String>,
    pub dependencies: HashSet<String>,
}

impl Node {
    pub fn new(name: String, node_type: NodeType) -> Self {
        Node {
            name,
            node_type,
            path: None,
            dependencies: HashSet::new(),
        }
    }

    pub fn with_path(mut self, path: String) -> Self {
        self.path = Some(path);
        self
    }

    pub fn add_dependency(&mut self, dep: String) {
        self.dependencies.insert(dep);
    }
}

#[derive(Debug, Default)]
pub struct ProjectGraph {
    pub nodes: HashMap<String, Node>,
    pub root_nodes: HashSet<String>,
}

impl ProjectGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_node(&mut self, node: Node) {
        self.nodes.insert(node.name.clone(), node);
    }

    pub fn add_dependency(&mut self, from: &str, to: &str) {
        if let Some(node) = self.nodes.get_mut(from) {
            node.add_dependency(to.to_string());
        }
    }

    pub fn get_node(&self, name: &str) -> Option<&Node> {
        self.nodes.get(name)
    }

    pub fn add_root(&mut self, name: String) {
        self.root_nodes.insert(name);
    }
}
