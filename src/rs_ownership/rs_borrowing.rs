/*
Sometimes you want to use a value without taking ownership of it 

Rust lets you do this by using a reference - this is called borrowing*/


fn borrow_location(){
    let x : String = String::from("Rust");
    // let b = a;//have to mention &a for reference  //instead of cloning we can also do this 
    let y= &x; //reference of the value : refernce is like look value without borrowing;

    println!("Memory location of a: {:p}",&x);
    println!("Memory location of b: {:p}",&y); //now b has same value, this memory location / ownership and borrowing works with only String datatype;
    /*
    Why Borrowing is Important:
    Borrowing helps you reuse values safely, without giving them away.
        -It lets you use values without taking ownership
        -It avoids cloning, which can be slow for large data
        -It makes your programs safer and faster

 */
}

fn clone_location(){
    let x : String = String::from("Welcome");
    let y : String = x.clone(); //clone can also be used to borrow the value without transfer of ownership 

    println!("Cloned memory location of x: {:p}",&x);
    println!("Cloned memory location of y: {:p}",&y);
}

fn ownership_location(){
    let mut x : String = String::from("Rust");
    println!("Memory location of x: {:p}",&x); //have to print here because once the value is borrowed we can't print the memorylocation, as the memory and value is of 'a' is removed 
    let y = x; 
    
    //The below code throws error ones the owner ship of the value is changed!
    // println!("Value of x is: {:p}",&x);// value is borrowed : Error: [E0382]
    x = String::from("Mocha");
    println!("Memory location of x:{:p}",&x);
    println!("Memory location of y:{:p}",&y);
}
fn main(){ 
    borrow_location();
    clone_location();
    ownership_location();

    // let a : String = String::from("Rust");
    // // let b = a;//have to mention &a for reference  //instead of cloning we can also do this
    // let b = &a;

    // println!("The b value is: {}",b);
    // println!("The a value is: {}",a); //now you can see we can borrow the value of a without ownership transfer


    
    // println!("The Memory location of the value a is {:p}",&a);
    // println!("The Memory location of the value b is {:p}",&b); //now both have different memory location 
}