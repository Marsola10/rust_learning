
pub fn learn_variables(){
  //Variables are imutable by default
  let language: &str = "Rust";
  println!("I am learning {}", language);

  
  // Use 'mut'to make a variable mutable
  let mut year = 2025;
  println!("The year is {}", year);

  year = 2026;
  println!("The year is {}", year);

  // I can also explicitly declare the tyoe of the variable
  let version: f32 = 1.00;
  println!("The version is {}", version);

}