# Booleans

Very often, in programming, you will need a data type that can only have one of two values, like:

* YES / NO
* ON / OFF
* TRUE / FALSE

For this, Rust has a `bool` data type, which is known as booleans.

Booleans represent values that are either `true` or `false`.

```Rust

fn boolean_type(){
    let mut isEmployee: bool = false;
    let userDesignation: bool = true; 

    if (userDesignation == true) {
        isEmployee = true; 
        println!("is User Employeed?: {}",isEmployee)
      
    }
}


fn main(){
    boolean_type();

}
```
