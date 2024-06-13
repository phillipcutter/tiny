use std::{
    fs::File,
    io::Write,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};
use std::sync::{Arc, Mutex};
use tiny::{
    codegen::{
        arm64::gen::GenContext,
        bin_compile::{assemble, link},
        detect::detect_platform,
    },
    ir::{builder::IrBuilder, visualization::graph::Graph},
    parser::{file_reader::FileReader, parser::Parser, tokenizer::Tokenizer},
    register_allocation::allocator::Allocator,
};


static TEST_COUNT: AtomicUsize = AtomicUsize::new(0);
static LOCK: once_cell::sync::Lazy<Arc<Mutex<()>>> = once_cell::sync::Lazy::new(|| Arc::new(Mutex::new(())));

fn get_test_folder_name() -> String {
    let _lock = LOCK.lock().unwrap(); // Acquire the lock

    let count = TEST_COUNT.fetch_add(1, Ordering::SeqCst);

    format!("test_{}", count)}

static PRINT_DOM_LABELS: bool = false;
static COMPILER_CSE: bool = true;
static STRICT_PARSING: bool = false;

fn test_prog_with_input(program: &str, input: &str, expected_output: &str) {
    let reader = FileReader::new_from_string(program.to_string());
    let mut tokenizer = Tokenizer::new(reader, STRICT_PARSING);
    let main;
    {
        let mut parser = Parser::new(tokenizer, STRICT_PARSING);

        main = parser.computation();
        tokenizer = parser.tokenizer;
    }

    let mut builder = IrBuilder::new(COMPILER_CSE, tokenizer.ident_table.clone());

    let ctx = builder.build_program_context(main);

    let mut graph = Graph::new(PRINT_DOM_LABELS, Some(tokenizer));

    graph.load_program(&ctx);

    graph.build();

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

    let arch = detect_platform().unwrap();

    let mut gen = GenContext::new(&arch, allocation);
    let res = gen.gen(&ctx);

    // Get temporary directory
    let mut temp_dir = std::env::temp_dir();

    // Add random new directory, and create path
    let folder_name = get_test_folder_name();
    temp_dir.push("tiny_compiler__".to_string() + &folder_name);
    // Delete the directory if it already exists
    std::fs::remove_dir_all(&temp_dir).unwrap_or_default();
    std::fs::create_dir_all(&temp_dir).unwrap();

    // Write to file
    let asm_filename = format!("{}/out.s", temp_dir.to_str().unwrap());
    let mut asm_output = File::create(asm_filename).unwrap();
    asm_output.write_all(res.as_bytes()).unwrap();

    // Compile the assembly file
    assemble(
        &arch,
        &format!("{}/out.s", temp_dir.to_str().unwrap()),
        &format!("{}/out.o", temp_dir.to_str().unwrap()),
    );
    link(
        &arch,
        &format!("{}/out.o", temp_dir.to_str().unwrap()),
        &format!("{}/out", temp_dir.to_str().unwrap()),
    );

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
    ($($name:ident: $value:expr,)*) => {
    $(
        #[test]
        fn $name() {
            let (filename, input, expected) = $value;
            let path = "tests/programs/msof/".to_string() + filename;
            // Open file at path
            let contents = std::fs::read_to_string(path).unwrap();

            // Do compilation
            test_prog_with_input(&contents, input, expected);

        }
    )*
    }
}

const MANDELBROT_OUTPUT: &str = include_str!("./mandelbrot_output.txt");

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

msof_tests! {
    test_msof_nested_if_while: ("nested_if_while.tny", "9\n6\n", "100"),
    test_msof_commutative_add_constant_prop: ("commutative_add_constant_prop.tny", "3", "5"),
    test_msof_commutative_mul_constant_prop: ("commutative_mul_constant_prop.tny", "7", "28"),
    test_msof_copyPropagation: ("copyPropagation.tiny", "8", "8"),
    test_msof_emptyFunc: ("emptyFunc.ty", "", "23"),
    test_msof_fibonacci1: ("fibonacci.ty", "5", "5\n"),
    test_msof_fibonacci2: ("fibonacci.ty", "9", "34\n"),
    test_msof_copyPropagationLoop: ("copyPropagationLoop.tiny", "8", "21\n"),
    test_msof_gcd: ("gcd.tiny", "", "11\n"),
    test_msof_just_add: ("just_add.ty", "", ""),
    test_msof_mandelbrot: ("mandelbrot.tiny", "", MANDELBROT_OUTPUT),
    test_msof_many_if_in_loop: ("many_if_in_loop.tiny", "3\n2", "9"),
    test_msof_nested_while: ("nested_while.tiny", "3\n7", "714"),
    test_msof_nestedif: ("nestedif.tiny", "8\n2", "0"),
    test_msof_phi_nesting: ("phi-nesting.tiny", "3\n18", "111\n17\n17\n111\n16\n16\n111\n15\n15\n111\n14\n14\n111\n13\n13\n111\n12\n12\n111\n11\n11\n10\n11\n"),
    test_msof_spilling: ("spilling.tiny", "1\n2\n3", "1234345"),
    test_msof_complex_void_call: ("testComplexVoidCall.txt", "", ""),
    test_msof_simple_return: ("testSimpleReturn.txt", "", ""),
    test_msof_simple_func: ("test_simple_func.ty", "", "69"),
    test_msof_simple_if_else1: ("test_simple_if_else.ty", "1","1"),
    test_msof_simple_if_else2: ("test_simple_if_else.ty", "-124","2"),
    test_msof_transcription1: ("transcription.tny", "1\n", "10"),
    test_msof_transcription2: ("transcription.tny", "7\n", "10"),
    test_msof_transcription3: ("transcription.tny", "-4\n", "10"),
    test_msof_transcription4: ("transcription.tny", "19\n", "20"),
    test_msof_triple_add: ("triple_add.ty", "", "3"),
    test_msof_while: ("while.ty", "", "10"),
    test_msof_while_2x: ("while_2x.ty", "", "11"),
    test_msof_while_if: ("while_if.ty", "", "10"),
    test_func_2x: ("func_2x.ty", "", "2\n"),
    test_inputcse: ("inputcse.tiny", "5", "500202"),
    test_uninitialized: ("uninitialized.tiny", "", "00"),
}

main_tests! {
    test_basic basic: ("2", "3"),
    test_if if: ("2", "2\n4\n4"),
    test_loop loop: ("-23", "10"),
    test_loop_if loop_if: ("2", "3\n1\n3\n1\n4\n1\n4\n1\n5\n1\n5\n1\n6\n1\n6\n1\n7\n1\n7\n1\n8\n1\n8\n1\n9\n1\n9\n1\n10\n1\n10\n1\n11\n1\n11\n1\n10"),
    test_simple_if_lt simple_if: ("3", "10"),
    test_simple_if_gt simple_if: ("15", "15"),
    test_simple_loop simple_loop: ("4", "4\n5\n6\n7\n8\n9\n10"),
    test_simple_loop2 simple_loop2: ("2", "2\n2\n2\n2\n2\n2\n2\n2\n2\n2\n10"),
    test_simple_loop_if simple_loop_if: ("3", "2\n-7"),
    test_big big: ("2\n3", "10\n4\n6\n-1\n6"),
    test_nested_while nested_while: ("3\n2", "2\n4"),
    test_many_if_in_loop many_if_in_loop: ("3\n2", "9"),
    test_spilling spilling: ("1\n2\n3", "1\n2\n3\n4\n3\n4\n5"),
    test_many_vals many_vals: ("", "1\n-1\n2\n-2\n3\n-3\n10\n11\n10\n12\n10\n13\n10"),
}

func_tests! {
    test_basic_func basic_func: ("2", "3"),
    test_params params: ("2", "7"),
    test_return1 return_val: ("5", "5"),
    test_return2 return_val: ("136", "136"),
    test_return3 return_val: ("-124", "-124"),
    test_many_params many_params: ("", "11"),
    test_func_spilling func_spilling: ("1\n2\n3", "1\n2\n3\n4\n3\n4\n5"),
    test_fib1 fibonacci: ("0", "0"),
    test_fib2 fibonacci: ("1", "1"),
    test_fib3 fibonacci: ("2", "1"),
    test_fib4 fibonacci: ("3", "2"),
    test_fib5 fibonacci: ("8", "21"),
    test_random random: ("4", "67228"),
    test_simple_if_with_func simple_if_with_func: ("3\n4", "11\n"),
}
