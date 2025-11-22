mod graph;
mod parsers;
mod renderer;

use clap::Parser;
use parsers::source_analyzer;
use parsers::AnalysisMode;
use renderer::TerminalRenderer;
use std::path::PathBuf;

/// A terminal-based project structure visualizer
///
/// Analyzes build systems (CMake, package.json) or source code to generate
/// dependency diagrams and detect coupling issues. Source-level analysis
/// currently supports C/C++ (extensible to other languages).
#[derive(clap::Parser, Debug)]
#[command(name = "cmake_it_clear")]
#[command(author = "Xethrus")]
#[command(version = "0.1.0")]
#[command(about = "Visualize project structure and detect coupling issues", long_about = None)]
struct Args {
    /// Path to project root directory or specific file
    #[arg(default_value = ".")]
    path: PathBuf,

    /// Analyze source code dependencies (C/C++) instead of build system
    #[arg(short, long)]
    source: bool,

    /// Show coupling metrics (fan-in/fan-out) and problematic files
    #[arg(short, long)]
    metrics: bool,

    /// Analyze a specific file's dependencies (fan-in/fan-out)
    #[arg(short, long)]
    file: Option<PathBuf>,

    /// Show verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() {
    let args = Args::parse();

    // Handle file-specific analysis
    if let Some(file_path) = args.file {
        analyze_specific_file(&file_path, args.verbose);
        return;
    }

    let root_path = match args.path.canonicalize() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error: Cannot access path '{}': {}", args.path.display(), e);
            std::process::exit(1);
        }
    };

    if !root_path.is_dir() {
        eprintln!("Error: Path '{}' is not a directory", root_path.display());
        std::process::exit(1);
    }

    if args.verbose {
        println!("Analyzing: {}", root_path.display());
    }

    // Determine analysis mode
    let mode = if args.source {
        AnalysisMode::SourceCode
    } else {
        AnalysisMode::BuildSystem
    };

    // Analyze the project
    let (graph, project_type) = parsers::analyze_project(&root_path, mode);

    println!("Detected: {}", project_type);

    // Show metrics if requested
    if args.metrics {
        show_metrics(&graph);
    }

    // Render the graph
    let renderer = TerminalRenderer::new(graph);
    renderer.render();
}

fn show_metrics(graph: &graph::ProjectGraph) {
    let metrics = source_analyzer::calculate_metrics(graph);

    if metrics.is_empty() {
        println!("No metrics to display.");
        return;
    }

    println!();
    println!("{}", "=".repeat(60));
    println!("COUPLING METRICS");
    println!("{}", "=".repeat(60));
    println!();

    // Find and display problematic files
    let problems = source_analyzer::find_problematic_files(&metrics);

    if !problems.is_empty() {
        println!("⚠️  POTENTIAL ISSUES DETECTED:\n");

        for (file, fan_in, fan_out, issue) in &problems {
            println!("  {} {}", "•".to_string(), issue);
            println!("    File: {}", file);
            println!("    Fan-in: {} | Fan-out: {}", fan_in, fan_out);
            println!();
        }
    } else {
        println!("✓ No significant coupling issues detected.\n");
    }

    // Show top files by fan-in and fan-out
    let mut by_fan_in: Vec<_> = metrics.iter().collect();
    by_fan_in.sort_by(|a, b| b.1 .0.cmp(&a.1 .0));

    let mut by_fan_out: Vec<_> = metrics.iter().collect();
    by_fan_out.sort_by(|a, b| b.1 .1.cmp(&a.1 .1));

    println!("Top 5 files by Fan-in (most depended upon):");
    for (file, (fan_in, fan_out)) in by_fan_in.iter().take(5) {
        println!("  {} - in:{} out:{}", file, fan_in, fan_out);
    }

    println!();
    println!("Top 5 files by Fan-out (most dependencies):");
    for (file, (fan_in, fan_out)) in by_fan_out.iter().take(5) {
        println!("  {} - in:{} out:{}", file, fan_in, fan_out);
    }

    println!();
}

fn analyze_specific_file(file_path: &PathBuf, verbose: bool) {
    let file_path = match file_path.canonicalize() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error: Cannot access file '{}': {}", file_path.display(), e);
            std::process::exit(1);
        }
    };

    if !file_path.is_file() {
        eprintln!("Error: '{}' is not a file", file_path.display());
        std::process::exit(1);
    }

    // Get project root (go up until we find a reasonable root)
    let project_root = file_path
        .parent()
        .and_then(|p| p.parent())
        .unwrap_or_else(|| file_path.parent().unwrap());

    if verbose {
        println!("Analyzing file: {}", file_path.display());
        println!("Project root: {}", project_root.display());
    }

    let mut analyzer = source_analyzer::SourceAnalyzer::new(project_root);

    match analyzer.analyze_single_file(&file_path) {
        Ok((dependencies, dependents)) => {
            println!();
            println!("{}", "=".repeat(60));
            println!("FILE ANALYSIS");
            println!("{}", "=".repeat(60));
            println!();
            println!("File: {}", file_path.display());
            println!();

            println!("Fan-out (dependencies): {}", dependencies.len());
            if !dependencies.is_empty() {
                println!("  This file includes:");
                for dep in &dependencies {
                    println!("    • {}", dep.display());
                }
            }
            println!();

            println!("Fan-in (dependents): {}", dependents.len());
            if !dependents.is_empty() {
                println!("  Included by:");
                for dep in &dependents {
                    println!("    • {}", dep.display());
                }
            }
            println!();

            // Assess coupling
            let total = dependencies.len() + dependents.len();
            if dependencies.len() > 15 {
                println!("⚠️  WARNING: High fan-out ({}) - this file depends on many others", dependencies.len());
            }
            if dependents.len() > 10 {
                println!("⚠️  WARNING: High fan-in ({}) - many files depend on this one", dependents.len());
            }
            if total > 20 {
                println!("⚠️  WARNING: High total coupling ({}) - consider refactoring", total);
            }
            if dependencies.len() <= 15 && dependents.len() <= 10 {
                println!("✓ Coupling levels look reasonable");
            }
            println!();
        }
        Err(e) => {
            eprintln!("Error analyzing file: {}", e);
            std::process::exit(1);
        }
    }
}
