//Scope
/*
Now that you understand how fuction work, it is important to learn how variable act inside and outside the functions
scope refers to where a variable is allowed to be used.
A variable only lives inside the block where it was created. A block is anything inside curly braces {} 
*/

static fnMessage: &str = "Outside the function!"; 
fn myFunction(){
    let message :&str = "Hello"; 
    println!("{}", message);
}

fn variable_block(){
    let score : i32 = 80;
    if score > 50{
        let result = "Pass";
        println!("Result: {}",result);
    }
    // print!("Result: {}",result)// Error: result is out of scope here
}
fn main(){
    println!("{}",fnMessage);
    myFunction();
    variable_block();
    // println!("{}",message) // can't access the message variable here 
}