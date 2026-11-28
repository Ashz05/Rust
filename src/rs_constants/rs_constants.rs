/*
Constants: 

constant variable are used to store values that never change
unlike regular variables, constants must be defined with a type (e.g; i32 or char) 
*/

// Creating a const 

fn create_constant(){
    // const birth_year = 1963;//it needs type of the datatype 
    const BIRTH_YEAR : i32 = 1982;
    const MINUTES_PER_HOUR : i32 = 60;

    println!("Year: {}", BIRTH_YEAR);
    println!("Minutes Per Hour: {}", MINUTES_PER_HOUR);

}
fn main(){
    create_constant();

}