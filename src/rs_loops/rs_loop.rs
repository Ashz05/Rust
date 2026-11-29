

fn loops(){
    let mut count = 0; 

    loop{
        println!("hello World!");
        count += 1; 

        if count == 3{
            break;
        }
    }
}

fn loop_return(){
    let mut count = 0;

    let loop_result= loop{
        println!("Hello world!");
        count += 1; 


        if count == 4{
            break count;   // Stop the loop and return the number 3
        }
    };

    println!("Loop stopped at {}",loop_result);
}

fn while_loop(){
    let mut i= 1; 
    while i <= 5{
        if i == 1{
            println!("Loop has started!");
        }
        print!("{} ",i);
        i += 1; 

        if i == 6 {
            println!("\nLoop has stopped!");
        }
    }
}

fn for_loop(){
    //exclusive range (at the end of the range value)
    for i in 1..6{
        print!("{} ",i);
    }

    //enclusive range (at the end of the range value)
    println!();
    for i in 1..=6{ //at the end of the range value add "={value}" to add the end value in range count!
        print!("{} ",i)
    } 
}
fn main(){
    // loops();
    loop_return();
    while_loop();
    for_loop();
}