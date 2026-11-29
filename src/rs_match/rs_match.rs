//Match 

/*Match: 
When you have many choices, using match is easier than writing lots of if...else.
match is used to select one of many code blocks to be executed: */

fn match_statements(days : i32){
    match days{
        1 => println!("Monday"),
        2 => println!("Tuesday"),
        3 => println!("Wednesday"),
        4 => println!("Thursday"),
        5 => println!("Friday"),
        6 => println!("Saturday"),
        7 => println!("Sunday"),
        _ => println!("Invalid Day!"),
    }
}

fn multiple_match(days : i32){
    match days{
        1 | 2 | 3 | 4 | 5  => println!("Weekdays"),
        6 | 7 => println!("Weekends"),
        _ => println!("Invalid Day!"),
    }
}

fn main(){
    let days : i32 = 4;
    match_statements(days);   
    multiple_match(days);  

}