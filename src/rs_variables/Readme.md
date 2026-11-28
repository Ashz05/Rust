
## Variables

Variables are containers for storing data values, like numbers and characters.

To create a variable in Rust, use the `let` keyword
and specify the name of the variable (*name* in this example):

```Rust
let name = "John";
println!("My first name is: {}", name);
```


### Using Placeholders in Order

When you use many placeholders, the values you pass are used in the same order.

In the example above:

* The first `{}` gets replaced with `name` ("John")
* The second `{}` gets replaced with `age` (30)

**Important:** The order matters. If you switch the values, the output will change:

```Rust
let name = "John"; 
let age = 30; 
println!("{} is {} years old.", age, name);
// Outputs 30 is John years old
```
