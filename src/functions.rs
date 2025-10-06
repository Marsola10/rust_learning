pub fn learn_functions(){
  println!("This is a functions called from another module!");
   another_function(5, 'h');


  // Functions can return values
  let sum = add_five(10);
  println!("10 + 5 is {}", sum);
  
}

// This function is private to the `functions` module.
// It can only be called by other functions within this file.
fn another_function(value: i32, unit_label: char){
  println!("The measurement is: {}{}", value, unit_label);
}

// This function takes an integer and returns an integer
fn add_five(x: i32) -> i32{
// In Rust, if the last line of a function is an expression
// without a semicolon, it is automatically returned.

  x + 5
}