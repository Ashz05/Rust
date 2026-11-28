/*
Data Types

Unlike many other programming languages, 
variables in Rust do not need to be declared with a specified type (like "String" for text or "Int" for numbers,
 if you are familiar with those from C or Java). */

fn datatypes(){
    let my_num = 15 ;
    let my_double = 5.99; 
    let my_letter = 'D';
    let my_bool = true; 
    let my_text = "Hello";

    println!("integer: {}",my_num);    
    println!("double: {}",my_double);    
    println!("character: {}",my_letter);    
    println!("boolean: {}",my_bool);
    println!("string: {}",my_text);    
}

fn number_types(){
    let temperature: i32 = -5; 
    let age: u32 = 25; 
    let marks: f32 = 452.34;



    println!("Temperature: {}", temperature);
    println!("Age: {}",age);
    println!("Marks: {}",marks);

    //i32 can store both positive and negative whole numbers 
    //u32 can store only zero or positive whole numbers 

    // u32 - u means unsigned  and 32 means (32-bits) which is 4 bytes 
    // i32 - can store only positive values also (32-bits) means 4 bytes 
    // f32 - can store floating point values  also (32- bits) means 4 bytes 
    // these number values ranging from 16 bits to 128 bits
}

fn character_type(){
    let myGrade: char = 'B';
    println!("{}",myGrade);
}

fn string_type(){
    let mut name: &str = "Jhon";
    name = "Jhon Doe";
    println!("name is {}", name);
}

fn boolean_type(){
    let mut isEmployee: bool = false;
    let userDesignation: bool = true; 

    if (userDesignation == true) {
        isEmployee = true; 
        println!("is User Employeed?: {}",isEmployee)
        
    }
}


fn main(){
    datatypes();
    number_types();
    character_type();
    string_type();
    boolean_type();

}