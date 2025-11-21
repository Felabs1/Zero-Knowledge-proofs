pragma circom 2.0.0;

template SumProduct() {

    // declarations of the signals
   signal input a;
   signal input b;

   signal output sum;
   signal output product; 

    // constraints
    sum <== a + b;
    product <== a * b;
}

component main = SumProduct();