//Functions in Rust 

//Every rust program has atleast one function, the main function ;

fn main(){ //runs only when there is main function(), if there are no main function it will throw an error 
    print_number(1);
    summation(1, 2);
    println!("{}",add_one(1));
    // diff_func();
    // diverging_fn(); crashes the thread completely

    let f : fn(i32) -> i32 = plus_one; // without type inference 

    let x = plus_one; //with type inference 

    let six = f(3);
    println!("Summation of value is (+1): {}",six);
    println!("Summation of value is (+1): {}",x(4));
}

fn print_number(x : i32){ 
    println!("x is {}", x);
}

fn summation(x : i32,y : i32){ //you must declare the types of function arguments.
    // let result : i32 = x + y; 
    println!("sum is: {}",x + y);

}//You separate arguments with a comma, both when you call the function, as well as when you declare it.
//Unlike let, you must declare the types of function arguments. This does not work:


fn add_one(mut x :i32) -> i32{
    x += 1;
    return x; 
}


//Rust is primarily an expression-based language. There are only two kinds of statements, and everything else is an expression. 

/*
Expressions returns a value, and statements do not. That's why we end up with 'not a;; control paths return a value' here: the statement x + 1: doesn't return a value' here : 
the statement x + 1; doesn't return a value. There are two kinds of statement in Rust: 'declaration statements' and 'expression statements'. Everything else is an expression. */

fn diff_func(){
    //In some languages, variable bindings can be written as expressions, not statements.
    // let x = (let y = 5);//throws error; 
    //In Rust, however, using let to introduce a binding is not an expression. The following will produce a compile-time error:
    let x : i32;
    let y : i32;
    // x = y = 5 not allowed by rust 
    x = 5; 
    y = 10 ; 
    println!("{}", x+y);
}

//Diverging functions 

//Rust has some special syntax for 'diverging functions', which are functions that do not return : 

fn diverging_fn(){
    panic!("This function never returns!")
    /*panic! is a macro, similar to println!() that we’ve already seen. Unlike println!(), panic!() causes the current thread of execution to crash with the given message.
    Because this function will cause a crash, it will never return,
    and so it has the type ‘!’, which is read ‘diverges’. */
}

//function pointers 
//we can also create variable bindings which point to functions: 


fn plus_one(i : i32) -> i32{
    i + 1
}

