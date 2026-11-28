//Booleans

/*
 Very often, in programming, you will need a data type that can only have one of two values, like:

    YES / NO
    ON / OFF
    TRUE / FALSE

For this, Rust has a bool data type, which is known as booleans.
Booleans represent values that are either true or false.
*/

fn employee_details(){
    let name : &str = "Jhon Doe";
    let age : i32 = 26; 
    let address : &str = "1st Clover Park street";
    let designation : &str = "Senior Software developer";
    let employeeExperince : i32 = 10; 
    let isEmployeed : bool = true; 
    let isSeniorEmployee: bool; 
    if employeeExperince > 3 {isSeniorEmployee = true ;}else{isSeniorEmployee = false;}
    let isManager : bool;
    if employeeExperince < 10{isManager = false;} else{isManager = true;}
    

    if isSeniorEmployee && isEmployeed && isManager {
        println!("{} is a Supervisor for all the employees",name)
    }
    else if isSeniorEmployee && isEmployeed && !isManager {
        println!("{} is a Team Lead for all the employees",name)
    }
    else if !isSeniorEmployee && isEmployeed{
        println!("{} is a Junior Employee",name)
    }
    else{
        println!("{} is not Employeed!",name)
    }

}

fn main(){
    employee_details();
}