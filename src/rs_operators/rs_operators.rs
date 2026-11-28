/*
Operators 
Operators are used to perform operations on values and variables.

Rust supports many common operators, like:

    Arithmetic Operators
    Assignment Operators
    Comparison Operators
    Logical Operators
 */

fn arithmetic_operators(){
    let add = 5 * 3; 
    let sub = 10 - 4 ;
    let mul = 6 * 2 ;
    let div = 12 / 3; 
    let rem = 10 % 3; 

    println!("Addition: {}", add);
    println!("Subtraction: {}", sub);
    println!("Multiplication: {}", mul);
    println!("Division: {}", div);
    println!("Remainder: {}", rem);


}

fn assignment_operators(){
    let mut x = 10; 
    
    x += 10; 
    println!("+ Assignment operator: {}", x);

    x -= 5; 
    println!("- Assignment operator: {}", x);

    x *= 5; 
    println!("* Assingment operator: {}", x);

     x /= 5; 
    println!("/ Assingment operator: {}", x);

    x %= 5; 
    println!("% Assingment operator: {}", x);

}

fn comparison_operators(){
    let a = 5;
    let b = 10;

    println!("5 == 10: {}", a == b);
    println!("5 != 10: {}", a != b);
    println!("5 < 10: {}", a < b);
    println!("5 >= 10: {}", a >= b);

}

fn logical_operators(){
    let logged_in = false; 
    let admin_access = true; 

    if logged_in && admin_access{
        println!("User has Admin access, and User is Currently Active!")
    }
    else if !logged_in && admin_access {
        println!("User is Offline and User is Admin!");
    }
    else if logged_in && !admin_access{
        println!("Normal User: Active");
    }
    else{
        println!("Not Logged In!");
    }
}
fn main(){
    arithmetic_operators();
    assignment_operators();
    comparison_operators();
    logical_operators();
}