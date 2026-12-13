fn main() {
    //! variables in default are immutable until using "mut"
    // let mut x = 5;
    // println!("The value of x is: {x}");
    // x = 6;
    // println!("The value of x is: {x}");

    //! constant is useful for reusable value
    // const THREE_HOURS_IN_SECONDS: u32 = 60 * 60 * 3;
    // println!("The constant : {THREE_HOURS_IN_SECONDS}");

    //! let shadowing works in scope just like javascript
    // let x = 5;
    // let x = x + 1;
    // {
    //     let x = x * 2;
    //     println!("The value of x in the inner scope is: {x}");
    // }
    // println!("The value of x is: {x}");


    //! so variables can be reassigned by shadowing it, but not by mutating it.
    // let spaces = "   ";
    // let spaces = spaces.len();
    // let mut spaces = "   ";
    // spaces = spaces.len();

    //! type declaration is impoptant in Rust
    // let guess: u32 = "42".parse().expect("Not a number!");
    // let guess = "42".parse().expect("Not a number!");
    // println!("{}",guess);

    //! rust use the i32 for integer and f64 for float as default data type when value is inferred
    // let z = 1; //i32 
    // let x = 2.0; // f64
    // let y: f32 = 3.0; // f32

    //! operation in rust
    // // addition
    // let sum = 5 + 10;
    // println!("{sum}");

    // // subtraction
    // let difference = 95.5 - 4.3;
    // println!("{difference}");

    // // multiplication
    // let product = 4 * 30;
    // println!("{product}");

    // // division
    // let quotient = 56.7 / 32.2;
    // let truncated = -5 / 3; // Results in -1
    // println!("{quotient}");
    // println!("{truncated}");

    // // remainder
    // let remainder = 43 % 5;
    // println!("{remainder}");

    //! boolean in rust
    // let t = true;
    // let f: bool = false; // with explicit type annotation

    //! character in rust
    // let c = 'z';
    // let z: char = 'ℤ'; // with explicit type annotation
    // let heart_eyed_cat = '😻';


    //! tuple in rust (not extendable but variety of type)
    // let tup: (i32, f64, u8) = (500, 6.4, 1);

    // let tup = (500, 6.4, 1);

    // let (x, y, z) = tup;

    // println!("The value of y is: {y}");

    // let x: (i32, f64, u8) = (500, 6.4, 1);

    // let five_hundred = x.0;

    // let six_point_four = x.1;

    // let one = x.2;

    // apparently you can access them using dot or destructuring

    //! array in rust (all must have the same type)

    // let a: [i32; 5] = [1, 2, 3, 4, 5];
    // let a = [3; 5]; // same as: let a = [3, 3, 3, 3, 3]; (useful? no?)

    // let a = [1, 2, 3, 4, 5];
    // let first = a[0];
    // let second = a[1];

}