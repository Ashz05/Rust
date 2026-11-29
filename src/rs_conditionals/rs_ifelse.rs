//if else conditionals statements 

fn conditionals_statements(){
    let a : i32 = 4; 
    let b : i32 = 5; 
    let c : i32 = if a > b {a} else {b};
    println!("C value is: {}",c);

    let time = 20;
    let greeting = if time < 18 { "Good day." } else { "Good evening." };
    println!("{}", greeting);

    //conditionals are really usefull, to check and verify if an condition will pass or fail;

    let is_admin : bool = false; 
    let is_user : bool = false;

    if is_user && is_admin{
        println!("SuperUser access Granted?: {}",is_admin);
    }
    else if is_user && !is_admin{
        println!("NormalUser acces Granted?: {}",is_user)
    }
    else{
        if is_admin{
             println!("Can Access: Admin? : {}",is_admin);
        }
        else {
             println!("Can Access?: {}",is_admin);
        }
       
    }
}

fn main(){
    conditionals_statements();
}