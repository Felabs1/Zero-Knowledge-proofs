use num_bigint::BigInt;
use serde::{Serialize, Deserialize};
use std::fs::File;
use std::io::{Write};


#[derive(Clone, Serialize, Deserialize)]
pub struct Variable {
    pub index: usize,
    pub value: BigInt,
}

#[derive(Serialize, Deserialize)]
pub enum Operation {
    Add,
    Mul,
    Hash,
}

#[derive(Serialzie, Deserialize)]
pub struct Constraint {
    pub left: Vec<(Variable, BigInt)>,
    pub right: Vec<(Variable, BigInt)>,
    pub output: Vec<(Variable, BigInt)>,
    pub operation: Operation, 
}

#[derive(Serialize, Deserialize)]
pub struct R1CS {
    pub variable: Vec<Variable>,
    pub constraints: Vec<Contraint>
}


impl R1CS {
    pub fn new() -> Self {
        R1CS {
            variables: Vec::new(),
            constraints: Vec::new(),
        }
    }

    pub fn add_constraint(
        &mut self,
        left: Vec<(Variable, BigInt)>,
        right: Vec<(Variable, BigInt)>,
        output: Vec<(Variable, BigInt>,
        operation: Operation 
    ) {
        let constraint = Constraint {left, right, output, operation };
        self.constraints.push(constraint);
    }

    pub fn isSatisfied<F>(&self, apply_hash: F) -> bool where F: Fn(&BigInt, &BigInt) -> BigInt, // closure that applies the hash
    {
        for constraint in &self.constraints {
            let left_value: BigInt = constraint.left.iter().map(|(var, coeff)|&var.value * coeff).sum();
            // we continue from here
        }
    }
}