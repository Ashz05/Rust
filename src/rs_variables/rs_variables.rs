/*
Variables :

Variables are containers for storing data values, like numbers and characters 
To create a variable in Rust, use the let keyword and specify the name of the variable*/

fn variables(){
    let name = "Jhon";
    println!("My First Name is {}", name);

}

fn user_details(){
    let name = "Doe";
    let age = 21; 
    let address = "1st Clover Street Park";

    println!("Name: {}\nAge: {}\nAddress: {}",name,age,address);
}

// What is {} 
/* 
Rust uses {} as a placeholder in println!() to show variables values.
you can use as many placeholder as you want!
 
Using Placeholders in Order
When you use many placeholders, the values you pass are used in the same order.*/


//Variables values can't be change by default:

fn change_variables(){
    // let fname = "Doe";
    // name = "Jhon Doe"; // Throws error
    // if you want to change value of the variable "you must use mut keyword"
    let mut name = "Doe"; 
    name = "Jhon Doe";
    println!("Change value of name: {}",name);
}

fn main(){
    variables();
    user_details();
    change_variables();
}
