//Ownership : 
/*
Rust uses "Ownership" to manage memory in safe way

Every value in rust has an owner. The owner is usually a variable.

Ownership Rules: 

--> Each value has one owner 
--> When the owner goes out of the scope, the value is deleted.
--> You can only have one owner at  a time, unless you borrow it
*/

//Example: 

fn main(){
    let mut a : String = String::from("Hello!");

    let mut heap = a.as_ptr();
    println!("Memory location of a(in stack): {:p}",&a); //stack address 
    println!("Memory location of a(in heap): {:p}",heap); //heap address
    let b = a; 

    heap = b.as_ptr();
    println!("Memory location of b(in stack): {:p}",&b); // notice how the ownership changed to b as the b is now point to the reference location of a
    println!("Memory location of b: {:p}",heap);
    a = String::from("Welcome!"); //once the value is borrowed, the value of the given variable should declare a new value in order to execute 
    //if the above code line is not initiated then the rustc throws error: error[E0382]
    println!("{}",a); 
    println!("{}", b);

    /*
    When we assign a to b, the ownership moves. This means only b can use the value now, because a is no longer valid.
    But simple types like numbers, characters and booleans are copied, not moved.
    This means you can still use the original variable after assigning it to another: */
    let num1 = 5; 
    let num2 = num1; 

    println!("{}",num1);
    println!("{}",num2);

    let char1 : char = 'A'; 
    let char2 = 'B';
    println!("{}",char1);
    println!("{}",char2);

    //if you really want to keep the original value and also assign it to another variable, you can use this .clone() method, which makes a copy of data: 

    let var1 : String = "Value1".to_string();
    let var2 : String = var1.clone();

    println!("{}",var1);
    println!("{}",var2);

    /*
    Why Ownership Matters

    Rust uses ownership to automatically free memory when it's no longer needed
    It prevents bugs like using memory that's already been deleted
    It is one of the reasons Rust is so safe and fast
    */
}