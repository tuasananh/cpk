mod compiler;
mod executor;

use std::fs;
use std::path::Path;

use crate::config::{BLUE, DEFAULT_TL_SECS, GREEN, RED, RESET, YELLOW};

pub fn run_tests(cpp_filename: &str, test_number: Option<usize>) -> Result<(), String> {
    let base_name = cpp_filename.strip_suffix(".cpp").unwrap_or(cpp_filename);
    let prefix = if cpp_filename == "sol.cpp" {
        String::new()
    } else {
        format!("{}.", base_name)
    };
    let executable_name = format!("./{}", base_name);

    println!("{}Compiling {}...{}", YELLOW, cpp_filename, RESET);
    compiler::compile_cpp(cpp_filename)?;
    println!("{}Compilation successful!{}\n", GREEN, RESET);

    match test_number {
        Some(test_num) => run_single_test(test_num, &prefix, &executable_name),
        None => run_all_tests(cpp_filename, &prefix, &executable_name),
    }
}

fn run_single_test(test_num: usize, prefix: &str, executable_name: &str) -> Result<(), String> {
    if test_num == 0 {
        return Err("Test number must be >= 1".to_string());
    }

    let in_file = format!("{}in{}", prefix, test_num);
    let out_file = format!("{}out{}", prefix, test_num);

    if !Path::new(&in_file).exists() || !Path::new(&out_file).exists() {
        return Err(format!(
            "Test {} not found ({}, {})",
            test_num, in_file, out_file
        ));
    }

    run_and_report_test(test_num, &in_file, &out_file, executable_name)
}

fn run_all_tests(cpp_filename: &str, prefix: &str, executable_name: &str) -> Result<(), String> {
    let mut i = 1usize;
    loop {
        let in_file = format!("{}in{}", prefix, i);
        let out_file = format!("{}out{}", prefix, i);

        if !Path::new(&in_file).exists() || !Path::new(&out_file).exists() {
            if i == 1 {
                println!("{}No tests found for {}{}", RED, cpp_filename, RESET);
            }
            break;
        }

        run_and_report_test(i, &in_file, &out_file, executable_name)?;
        i += 1;
    }

    Ok(())
}

fn run_and_report_test(
    test_number: usize,
    in_file: &str,
    out_file: &str,
    executable_name: &str,
) -> Result<(), String> {
    println!("{}--- Test {} ---{}", BLUE, test_number, RESET);

    let input_data = fs::read_to_string(in_file)
        .map_err(|e| format!("Failed to read input file {}: {}", in_file, e))?;
    let expected_output = fs::read_to_string(out_file)
        .map_err(|e| format!("Failed to read output file {}: {}", out_file, e))?;

    let exec_result = executor::execute_with_input(executable_name, &input_data, DEFAULT_TL_SECS)?;

    if exec_result.timed_out {
        println!(
            "{}TIME LIMIT EXCEEDED (>{}s){}\n",
            RED, DEFAULT_TL_SECS, RESET
        );
        return Ok(());
    }

    let result_trimmed = exec_result.output.trim();
    let expected_trimmed = expected_output.trim();

    if result_trimmed == expected_trimmed {
        println!("{}PASSED{} ({:?})\n", GREEN, RESET, exec_result.elapsed);
    } else {
        println!("{}FAILED{} ({:?})\n", RED, RESET, exec_result.elapsed);
        println!("{}Expected:{}", YELLOW, RESET);
        println!("{}\n", expected_trimmed);
        println!("{}Got:{}", YELLOW, RESET);
        println!("{}\n", result_trimmed);
    }

    Ok(())
}
