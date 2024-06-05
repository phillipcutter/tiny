use std::{fs::File, io::Write, iter, path::Path, process::Command};

use tiny::{
    codegen::arm64::gen::GenContext,
    ir::{builder::IrBuilder, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
    register_allocation::allocator::Allocator,
};

use clap::{Parser as ClapParser, Subcommand};

#[derive(ClapParser, Debug, Clone)]
#[command(author = "Phillip Cutter", version, about = "An optimizing compiler for the Tiny language", long_about = None, help_template="\
{before-help}{name} {version} by {author}
{about-with-newline}
{usage-heading} {usage}

{all-args}{after-help}
")]
struct Args {
    #[command(subcommand)]
    cmd: Commands,

    /// Disable strict parsing mode (allows for negative numbers)
    #[arg(long, action, default_value_t = true, global = true)]
    disable_strict: bool,

    /// Perform common enable subexpression elimination (NOTE POSSIBLY NOT WORKING)
    #[arg(long, action, default_value_t = true, global = true)]
    disable_cse: bool,

    /// Number of registers allowed, min of 3, max of 32
    #[arg(long, default_value = "5", global = true, value_parser = clap::value_parser!(u32).range(3..=32))]
    num_registers: u32,

    /// Graph output file
    #[arg(long, value_name = "filename", global = true)]
    graph: Option<String>,

    /// Use domination labels in DOT graph visualization
    #[arg(long, alias = "dom", action, default_value_t = false, global = true)]
    enable_dom_labels: bool,

    /// Disable assembly compilation
    #[arg(
        long,
        alias = "no-asm-build",
        action,
        default_value_t = false,
        global = true
    )]
    disable_asm_build: bool,
}

#[derive(Subcommand, Debug, Clone)]
enum Commands {
    Build {
        /// Input file of Tiny source code build
        filename: String,

        /// Assembly output file
        #[arg(long = "asm", value_name = "asm")]
        asm_output: Option<String>,

        /// Binary output file
        #[arg(long = "bin", value_name = "bin")]
        bin_output: Option<String>,
    },
    Run {
        /// Input file of Tiny source code build and run
        filename: String,

        /// Assembly output file
        #[arg(long = "asm", value_name = "filename")]
        asm_output: Option<String>,

        /// Binary output file, if not provided the file will not be saved
        #[arg(long = "bin", value_name = "filename")]
        bin_output: Option<String>,
    },
}

fn main() {
    let args = Args::parse();

    let filename = match &args.cmd {
        Commands::Run { filename, .. } => filename.clone(),
        Commands::Build { filename, .. } => filename.clone(),
    };
    let reader = FileReader::new(filename.clone());
    let mut tokenizer = Tokenizer::new(reader, !args.disable_strict);
    let main;
    {
        let mut parser = Parser::new(tokenizer, !args.disable_strict);

        main = parser.computation();
        tokenizer = parser.tokenizer;
    }

    let mut builder = IrBuilder::new(!args.disable_cse, tokenizer.ident_table.clone());

    let ctx = builder.build_program_context(main);

    if let Some(graph_filename) = args.graph {
        let mut graph = Graph::new(args.enable_dom_labels, Some(tokenizer));

        graph.load_program(&ctx);

        let res = graph.build();

        // Write to file
        use std::fs::File;
        use std::io::Write;
        let mut graph_file = File::create(&graph_filename).unwrap();
        graph_file.write_all(res.as_bytes()).unwrap();

        println!("Graph written to {}", &graph_filename);
    }

    println!("Allocating to {} registers...", args.num_registers);

    let mut allocator = Allocator::new(args.num_registers as usize);

    let alloc_result = allocator.allocate(&ctx);

    // If max register is > 16, panic
    for assignments in alloc_result.iter() {
        if assignments.assignments.values().copied().max().unwrap_or(0) > 32 {
            panic!("Register allocation failed, max register > 16");
        }
    }

    let mut gen = GenContext::new(alloc_result);
    let assembly_source = gen.gen(&ctx);

    let mut keep_asm = true;
    let asm_filename = match &args.cmd {
        Commands::Run { asm_output, .. } => asm_output.clone(),
        Commands::Build { asm_output, .. } => asm_output.clone(),
    }
    .unwrap_or_else(|| {
        keep_asm = false;
        filename.clone() + ".s"
    });

    if keep_asm {
        println!("Writing ASM to {}", &asm_filename);
    }

    // Write ASM to file
    let mut asm_file = File::create(&asm_filename).unwrap();
    asm_file.write_all(assembly_source.as_bytes()).unwrap();

    if !args.disable_asm_build {
        println!("\nCompiling ASM...");

        let object_filename = filename.clone() + ".o";

        let assemble_result = Command::new("as")
            .args(&["-arch", "arm64", "-o", &object_filename, &asm_filename])
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .output()
            .expect("failed to compile asm");

        // If compilation failed, print error
        if !assemble_result.status.success() {
            println!("Assembler failed, exiting...");
            return;
        }

        // Get output filename from struct or just strip .tiny from input filename
        let mut keep_binary = true;
        let binary_output = match &args.cmd {
            Commands::Run { bin_output, .. } => bin_output.clone(),
            Commands::Build { bin_output, .. } => bin_output.clone(),
        }
        .unwrap_or_else(|| {
            keep_binary = false;
            Path::new(&filename.clone().strip_suffix(".tiny").unwrap().to_string())
                .file_name()
                .unwrap()
                .to_str()
                .unwrap()
                .to_string()
        });

        // Run xcrun -sdk macosx --show-sdk-path
        let lib_path = String::from_utf8(
            Command::new("xcrun")
                .args(&["-sdk", "macosx", "--show-sdk-path"])
                .output()
                .expect("failed to get syslibroot")
                .stdout,
        )
        .unwrap()
        .strip_suffix("\n")
        .unwrap()
        .to_string();

        let link_result = Command::new("ld")
            .args(&[
                "-o",
                &binary_output,
                &object_filename,
                "-lSystem",
                "-syslibroot",
                &lib_path,
                "-e",
                "bb1",
                "-arch",
                "arm64",
            ])
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .output()
            .expect("failed to link");

        if !link_result.status.success() {
            println!("Linker failed, exiting...");
            return;
        }

        if !keep_asm {
            std::fs::remove_file(&asm_filename).unwrap();
        }
        std::fs::remove_file(&object_filename).unwrap();

        // If we're just building, return
        if let Commands::Build { .. } = args.cmd {
            return;
        }

        println!("\nRunning compiled binary...");

        let call_binary_output_path = std::env::current_dir().unwrap().join(&binary_output);

        if !keep_binary {
            // Add ctrl+c (SIGINT) handler to remove binary on exit
            let binary_output_handler = binary_output.clone();
            ctrlc::set_handler(move || {
                println!("\nRemoving binary...");
                std::fs::remove_file(&binary_output_handler).unwrap();
                std::process::exit(0);
            })
            .unwrap();
        }

        // Run the compiled binary, stream stdout/stdin/stderr to parent process
        let result = Command::new(&call_binary_output_path)
            .stdin(std::process::Stdio::inherit())
            .stdout(std::process::Stdio::inherit())
            .stderr(std::process::Stdio::inherit())
            .output()
            .expect("failed to execute process");

        // If only run, don't keep binary
        if !keep_binary {
            if let Commands::Run { .. } = args.cmd {
                std::fs::remove_file(&binary_output).unwrap();
            }
        }

        // Return status from command
        std::process::exit(result.status.code().unwrap_or(1));
    }
}
