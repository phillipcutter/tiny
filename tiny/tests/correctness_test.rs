use std::{
    fs::File,
    io::Write,
    process::{Command, Stdio},
    time::{SystemTime, UNIX_EPOCH},
};

use tiny::{
    codegen::arm64::gen::GenContext,
    ir::{builder::IrBuilder, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
    register_allocation::allocator::Allocator,
};

fn pseudo_random() -> String {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .subsec_nanos()
        .to_string()
}

static PRINT_DOM_LABELS: bool = false;
static COMPILER_CSE: bool = true;

fn test_prog_with_input(program: &str, input: &str, expected_output: &str) {
    let reader = FileReader::new_from_string(program.to_string());
    let mut tokenizer = Tokenizer::new(reader);
    let main;
    {
        let mut parser = Parser::new(tokenizer);

        main = parser.computation();
        tokenizer = parser.tokenizer;
    }

    let mut builder = IrBuilder::new(COMPILER_CSE, Some(tokenizer.ident_table.clone()));

    let ctx = builder.build_program_context(main);

    let mut graph = Graph::new(PRINT_DOM_LABELS, Some(tokenizer));

    graph.load_program(&ctx);

    let res = graph.build();

    // Write to file
    // use std::fs::File;
    // use std::io::Write;
    // let mut graph_file = File::create("./test/graph.dot").unwrap();
    // graph_file.write_all(res.as_bytes()).unwrap();

    // let graph_filename = format!("./test/graph/{}.dot", filename);
    // let path = std::path::Path::new(&graph_filename);
    // let prefix = path.parent().unwrap();
    // std::fs::create_dir_all(prefix).unwrap();

    // let mut graph_test_output = File::create(&graph_filename).unwrap();
    // graph_test_output.write_all(res.as_bytes()).unwrap();

    let REGISTERS = 3;
    let mut allocator = Allocator::new(REGISTERS);
    let allocation = allocator.allocate(&ctx);

    // If max register is > 16, panic
    for alloc in allocation.iter() {
        if alloc.assignments.values().copied().max().unwrap_or(0) > REGISTERS {
            panic!(
                "Register allocation failed, max register > {REGISTERS}, max: {:?}",
                alloc.assignments.values().copied().max().unwrap()
            );
        }
    }

    let mut gen = GenContext::new(allocation);
    let res = gen.gen(&ctx);

    // Get temporary directory
    let mut temp_dir = std::env::temp_dir();

    // Add random new directory, and create path
    temp_dir.push("tiny_compiler__".to_string() + &pseudo_random());
    std::fs::create_dir_all(&temp_dir).unwrap();

    // Write to file
    let asm_filename = format!("{}/out.s", temp_dir.to_str().unwrap());
    let mut asm_output = File::create(asm_filename).unwrap();
    asm_output.write_all(res.as_bytes()).unwrap();

    // Copy makefile to temp dir
    let makefile = include_str!("Makefile");
    let makefile_filename = format!("{}/Makefile", temp_dir.to_str().unwrap());
    let mut makefile_output = File::create(makefile_filename).unwrap();
    makefile_output.write_all(makefile.as_bytes()).unwrap();

    // Cd into test and run `make` to compile the asm
    let res = Command::new("make")
        .current_dir(&temp_dir)
        .stderr(std::process::Stdio::inherit())
        .output()
        .expect("failed to compile asm");

    // If compilation failed, print error
    assert_eq!(res.status.success(), true);
    if !res.status.success() {
        println!("Compilation failed");
        return;
    }

    println!("\nRunning compiled binary...");

    // Run the compiled binary, stream stdout/stdin/stderr to parent process
    let mut child = Command::new("./out")
        .current_dir(&temp_dir)
        .stdin(Stdio::piped())
        .stderr(Stdio::inherit())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();

    // Print out dir
    println!("Dir: {:?}", temp_dir);

    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(input.as_ref()).unwrap();
    }

    let output = child.wait_with_output().unwrap();

    let out_str = String::from_utf8(output.stdout).unwrap();
    println!("Output: {}", out_str);

    // Check if output matches expected output
    assert_eq!(out_str, expected_output);
}

macro_rules! main_tests {
    ($($name:ident $filename:ident: $value:expr,)*) => {
    $(
        #[test]
        fn $name() {
            let (input, expected) = $value;

            // Do compilation
            test_prog_with_input(include_str!(concat!("programs/", stringify!($filename), ".tiny")), input, expected);

        }
    )*
    }
}

macro_rules! msof_tests {
    ($($name:ident $filename:ident: $value:expr,)*) => {
    $(
        #[test]
        fn $name() {
            let (input, expected) = $value;

            // Do compilation
            test_prog_with_input(include_str!(concat!("programs/msof/", stringify!($filename), ".tiny")), input, expected);

        }
    )*
    }
}

macro_rules! func_tests {
    ($($name:ident $filename:ident: $value:expr,)*) => {
    $(
        #[test]
        fn $name() {
            let (input, expected) = $value;

            // Do compilation
            test_prog_with_input(include_str!(concat!("programs/functions/", stringify!($filename), ".tiny")), input, expected);

        }
    )*
    }
}

main_tests! {
    test_basic basic: ("2", "3\n"),
    test_if if: ("2", "2\n4\n4\n"),
    test_loop loop: ("-23", "10\n"),
    test_loop_if loop_if: ("2", "3\n1\n3\n1\n4\n1\n4\n1\n5\n1\n5\n1\n6\n1\n6\n1\n7\n1\n7\n1\n8\n1\n8\n1\n9\n1\n9\n1\n10\n1\n10\n1\n11\n1\n11\n1\n10\n"),
    test_simple_if_lt simple_if: ("3", "10\n"),
    test_simple_if_gt simple_if: ("15", "15\n"),
    test_simple_loop simple_loop: ("4", "4\n5\n6\n7\n8\n9\n10\n"),
    test_simple_loop2 simple_loop2: ("2", "2\n2\n2\n2\n2\n2\n2\n2\n2\n2\n10\n"),
    test_simple_loop_if simple_loop_if: ("3", "2\n-7\n"),
    test_big big: ("2\n3", "10\n4\n6\n-1\n6\n"),
    test_nested_while nested_while: ("3\n2", "2\n4\n"),
    test_many_if_in_loop many_if_in_loop: ("3\n2", "9\n"),
    test_spilling spilling: ("1\n2\n3", "1\n2\n3\n4\n3\n4\n5\n"),
    test_many_vals many_vals: ("", "1\n-1\n2\n-2\n3\n-3\n10\n11\n10\n12\n10\n13\n10\n"),
}

func_tests! {
    test_basic_func basic_func: ("2", "3\n"),
    test_params params: ("2", "7\n"),
    test_return1 return_val: ("5", "5\n"),
    test_return2 return_val: ("136", "136\n"),
    test_return3 return_val: ("-124", "-124\n"),
    test_many_params many_params: ("", "11\n"),
    test_func_spilling func_spilling: ("1\n2\n3", "1\n2\n3\n4\n3\n4\n5\n"),
    test_fib1 fibonacci: ("0", "0\n"),
    test_fib2 fibonacci: ("1", "1\n"),
    test_fib3 fibonacci: ("2", "1\n"),
    test_fib4 fibonacci: ("3", "2\n"),
    test_fib5 fibonacci: ("8", "21\n"),
}

msof_tests! {
    test_nested_if_while nested_if_while: ("9\n6\n", "10\n0\n"),
}
