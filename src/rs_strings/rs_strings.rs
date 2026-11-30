//Rust Strings 

//Strings

/*
String are used to store text 
you have already learned that you can use the &str type to create a string*/


fn fnString() -> String{
    let mut text : String = String::from("Old String!");
    println!("before change the text: {}",text);
    println!("Memory address before changing! {:p}",&text);
    text = String::from("New String!");
    println!("Memory address after changing! {:p}",&text);
    return text; 
}
//to check the memory location of any datatype(variable or function);

fn memory_pointer(entity : &str) -> *const &str{
    let pointer = std::ptr::addr_of!(entity);
    return pointer;
}

fn change_string(){
    let mut text : String = "Welcome to Rust".to_string();
    println!("Memory Location of the Text String: {:p}",&text);

    text.push_str(" Programming!");
    println!("Memory Location of the Text String: {:p}",&text); //original variable memory location is not affected unlike other programming language, where the reference location of the variable will change 

}


fn concatenate_string(){
    //Way - 1; 
    let s1 = String::from("Hello");
    let s2 : String = String::from("World!");
    let s3 : String = String::from("Rust is Great!");
    let result1 = format!("{} {} {}",s1,s2,s3);
    println!("{}", result1);

    //Way - 2; 
    let t1 : String = String::from("Welcome!");
    let t2 : String = String::from("Let's Get Started!");
    let result2 : String = t1 + " " + &t2 + " ";
    println!("{}",result2)
    /*
    Note: You can only add a &str to a String with +. That is why &s2 and &s3 (a string slice) is used here.
    Good to know: format! is often the preferred choice than using + for combining strings. */

}

fn str_length(text : &str){
    //to get the length of the string 
    let length_str = text.len();
    println!("Length of the given string is {}",length_str);

}

fn string_length(text : String) -> usize{
    let length_string = text.len();
    return length_string;
}

fn main(){
    let greeting: &str = "Hello";
    let greet = "Welcome to Rust!".to_string();
    let text : String = String::from("Hello World!");
    println!("{}",greeting);
    println!("{}",greet);
    println!("{}",text);    

    println!("Result of function is: {}", fnString());
    println!("Memory Location of the Entity is: {:p}",memory_pointer("Pointer"));
    change_string();
    concatenate_string();
    str_length("Welcome");
    println!("Length of the String is: {}",string_length("text".to_string()));
}
