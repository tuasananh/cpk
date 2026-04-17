use serde::Deserialize;

#[derive(Deserialize, Debug)]
pub struct TestCase {
    pub input: String,
    pub output: String,
}

#[derive(Deserialize, Debug)]
pub struct BatchInfo {
    pub size: usize,
}

#[derive(Deserialize, Debug)]
#[allow(non_snake_case)]
pub struct ProblemPayload {
    pub name: String,
    pub tests: Vec<TestCase>,
    pub batch: Option<BatchInfo>,
}
