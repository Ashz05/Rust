## Conditions and If..Else

You already know that Rust supports familiar comparison conditions from mathematics, such as:

* Less than: **a < b**
* Less than or equal to: **a <= b**
* Greater than: **a > b**
* Greater than or equal to: **a >= b**
* Equal to **a == b**
* Not Equal to: **a != b**

You can use these conditions to perform different actions for different decisions.

Rust has the following conditional statements:

* Use `if` to specify a block of code to be executed, if a specified condition is
  `true`
* Use `else` to specify a block of code to be executed, if the same condition is
  `false`
* Use `else if` to specify a new condition to test, if the first condition is
  `false`
* Use `match` to specify many alternative blocks of code to be executed

**Note:** Unlike many other programming languages, `if..else` can be used as a statement or as an expression (to assign a value to a variable) in Rust.

## Don't Mix Types

**Note:** The value from `if` and `else` must be the same type, like two pieces of text or two numbers (in the example above, both are strings).

When you mix types, like a string and an integer, you'll get an error:

```Rust
let number = 5;
let result = if number < 10 { "Too small" } else { 100 };
println!("{}", result);
```
