use std::fs;
use std::path::Path;

use crate::config::{BLUE, RESET};
use crate::types::ProblemPayload;

const CPP_TEMPLATE: &str = "#include <bits/stdc++.h>\nusing namespace std;\n\nvoid solve() {\n\n}\n\nint main() {\n    ios_base::sync_with_stdio(false);\n    cin.tie(NULL);\n    int t = 1;\n    // cin >> t;\n    while (t--) solve();\n    return 0;\n}\n";

pub fn process_payload(payload: ProblemPayload, is_contest: bool) {
    if !is_contest {
        let folder_name = payload.name.replace(|c: char| !c.is_alphanumeric(), "_");
        fs::create_dir_all(&folder_name).expect("Failed to create folder");

        let sol_path = Path::new(&folder_name).join("sol.cpp");
        if !sol_path.exists() {
            fs::write(&sol_path, CPP_TEMPLATE).expect("Failed to write solution template");
        }

        for (index, test) in payload.tests.iter().enumerate() {
            fs::write(
                Path::new(&folder_name).join(format!("in{}", index + 1)),
                &test.input,
            )
            .expect("Failed to write input file");
            fs::write(
                Path::new(&folder_name).join(format!("out{}", index + 1)),
                &test.output,
            )
            .expect("Failed to write output file");
        }

        println!(
            "{}Created folder '{}' with sol.cpp and {} tests.{}",
            BLUE,
            folder_name,
            payload.tests.len(),
            RESET
        );
    } else {
        let prefix = payload
            .name
            .split('.')
            .next()
            .unwrap_or(&payload.name)
            .trim();

        let cpp_path = format!("{}.cpp", prefix);
        if !Path::new(&cpp_path).exists() {
            fs::write(&cpp_path, CPP_TEMPLATE).expect("Failed to write problem template");
        }

        for (index, test) in payload.tests.iter().enumerate() {
            fs::write(format!("{}.in{}", prefix, index + 1), &test.input)
                .expect("Failed to write contest input file");
            fs::write(format!("{}.out{}", prefix, index + 1), &test.output)
                .expect("Failed to write contest output file");
        }

        println!(
            "{}Created {}.cpp and {} tests.{}",
            BLUE,
            prefix,
            payload.tests.len(),
            RESET
        );
    }
}
