// This line is COMMENTED OUT - it would cause an error
// Variables declared outside functions must be 'const' or 'static', not 'let'
// let age3 = 25;

// CONSTANT declaration OUTSIDE the main function (global scope)
// 'const' = constant value that NEVER changes
// 'PI2' = constant name (must be UPPERCASE by convention)
// ': f64' = type annotation (64-bit floating point number - REQUIRED for constants)
// '= 3.14' = the value assigned
const PI2: f64 = 3.14;

// The main function - program starts here
fn main() {
    // ==========================================
    // IMMUTABLE VARIABLES (default in Rust)
    // ==========================================

    // Create an IMMUTABLE variable 'age1' with value 25
    // 'let' = declares a variable
    // By default, variables are IMMUTABLE (cannot be changed)
    let age1 = 25;
    println!("value of age1 is: {age1}");

    // These lines are COMMENTED OUT - they would cause a COMPILE ERROR
    // You CANNOT change an immutable variable
    // age1 = 26;  // ❌ ERROR: cannot assign twice to immutable variable
    // println!("value of age1 is: {age1}");


    // ==========================================
    // MUTABLE VARIABLES
    // ==========================================

    // Create a MUTABLE variable using 'mut' keyword
    // 'mut' = mutable, means the value CAN be changed
    let mut age2 = 25;
    println!("value of age2 is: {age2}");

    // Now we CAN change age2 because it's mutable
    age2 = 26;  // ✅ This works!
    println!("value of age2 is: {age2}");


    // ==========================================
    // CONSTANTS
    // ==========================================

    // This line is COMMENTED OUT - it would cause an ERROR
    // Constants MUST have a type annotation (': f64', ': i32', etc.)
    // const PI1 = 3.14;  // ❌ ERROR: missing type annotation
    // println!("value of pi1 is: {PI1}");

    // Print the GLOBAL constant PI2 (declared outside main)
    println!("value of Pi2 is: {PI2}");

    // Declare a LOCAL constant inside main function
    // 'const' = constant (never changes)
    // 'PI3' = name (UPPERCASE convention)
    // ': f32' = type (32-bit floating point - REQUIRED)
    // '= 3.14' = value
    const PI3: f32 = 3.14;
    println!("value of pi3 is: {PI3}");

    // Constants can be calculated at COMPILE TIME
    // The calculation (60 * 60 * 3) happens when the program is compiled, not when it runs
    // This is allowed because all values are known at compile time
    const THREE_HOURS_IN_SECOND: i32 = 60 * 60 * 3;
    println!("Three hours is {THREE_HOURS_IN_SECOND}");

    // These lines are COMMENTED OUT - they would cause an ERROR
    // Constants CANNOT use runtime values (like variables)
    // 'age2' is a variable, and its value is only known at RUNTIME
    // const NOT_RUN_TIME_COMPILED: i32 = 60 * 60 * 3 + age2;  // ❌ ERROR!
    // println!("Three hours is {NOT_RUN_TIME_COMPILED}");


    // ==========================================
    // SHADOWING (Re-declaring variables)
    // ==========================================

    // Create a variable 'apples' with value 10
    let apples = 10;
    println!("apples is {apples}");

    // SHADOWING: Create a NEW variable with the SAME name
    // This is NOT mutation - it's creating a new variable that hides the old one
    // The old 'apples' still exists in memory, but we can't access it anymore
    let apples = apples + 20;  // apples are now 30
    println!("apples is {apples}");

    // These lines are COMMENTED OUT - they would cause an ERROR
    // Even with 'mut', you CANNOT change the TYPE of variable
    // let mut apples1 = 30;  // apples1 is an integer (i32)
    // println!("apples1 is {apples1}");
    // apples1 = true;  // ❌ ERROR: trying to assign bool to i32

    // BUT with SHADOWING, you CAN change the type:
    // let apples1 = 30;      // integer
    // let apples1 = true;    // ✅ This would work! New variable, different type

}