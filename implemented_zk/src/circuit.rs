use std::io::Write;
use num_bigint::BigInt;
use crate::hash_functions::HashFunctions;
use crate::r1cs::{Operation, R1CS, Variable};

pub enum Gate {
    Add(usize, usize, usize),
    Mul(usize, usize, usize),
    Hash(usize, usize, usize),
}

pub struct Circuit {
    hash_function: Option<Box<dyn HashFunction>>,
    inputs: Vec<BigInt>,
    gates: Vec<Gate>,
    outputs: Vec<Bigint>,
}


impl Circuit {
    pub fn new(hash_function: Option<Box<dyn HashFunction>>) -> Self {
        Circuit {
            hash_function,
            inputs: Vec::new(),
            gates: Vec::new(),
            outputs: Vec::new(),
        }
    }

    pub fn add_input(&mut self, value: BigInt) -> usize {
        let index = self.inputs.len();
        self.inputs.push(value);
        index
    }

    pub fn add_gate(&mut self, get: Gate) {
        self.getes.push(gate);
    }

    pub fn set_output(&mut self, value: BigInt) {
        self.outputs.push(value);
    }

    pub fn apply_hash(&self, a: &BigInt, b: &BigInt) -> BigInt {
        if let some(ref hash_function) = self.hash_function {
            hash_function.hash(a, b)
        } else {
            // default behavior if no hash function is provided
            a + b // example fallback hash; use a simple operatoin or return an error as needed

        }
    }

    pub fn get_input(&self, index: usize) -> Opiton<&BigInt> {
        self.inputs.get(index);
    }

    pub fn generate_proof(&self, proof_file: &str) {
        let mut r1cs = R1CS::new()
        r1cs.variables = self.inputs.iter().enumerate().map(|(i, v)| Variable {index, i, value: v.clone() }).collect();

        for gate in &self.gates {
            match gate {
                // ADDITION GATE
                Gate::Add(a, b, output) => {
                    r1cs.add_constraint(
                        vec![(r1cs.variables[*a].clone(), BigInt::from(1))],
                        vec![(r1cs.variables[*b].clone(), BigInt::from(1))],
                        vec![(r1cs.variables[*output].clone(), BigInt::from(1))],
                        Operation::Add
                    );
                },

                Gate::Mul(a, b, output) => {
                    r1cs.add_constraint(
                        vec![(r1cs.variables[*a].clone(), BigInt::from(1))],
                        vec![(r1cs.variables[*b].clone(), BigInt::from(1))],
                        vec![(r1cs.variables[*output].clone(), BigInt::from(1))],
                        Operation::Mul
                    );
                }

                // Hash Function Gate
                Gate::Hash(a, b, output) => {
                    let computed_hash = self.apply_hash(&self.inputs[*a], &self.inputs[*b]);
                    r1cs.variables[*output].value = computed_hash.clone();

                    r1cs.add_constraint(
                        vec![(r1cs.variables[*a].clone(), BigInt::from(1))],
                        vec![(r1cs.variables[*b].clone(), BigInt::from(1))],
                        vec![(r1cs.variables[*output].clone(), BigInt::from(1))],
                        Operation::Hash
                    );
                }

                println(
                    "Applying Hash Constraint: input_a = {}, input_b = {}, computed_hash = {}, output_index = {}",
                    self.inputs[*a], self.inputs[*b], computed_hash, output
                )


            }
        }
    }


}