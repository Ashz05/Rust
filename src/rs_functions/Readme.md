# Functions

A function is a block of code that only runs when you call it.

Functions are used to organize your code, avoid repeating yourself, and make your program easier to understand.

---

## Creating a Function

To create a function, use the `fn` keyword, followed by the function name and a set of parentheses `()`
and curly braces `{}`

```Rust
fn function_name() {
  // code to be executed
}
```

## Calling a Function

Now that you have created a function, you can execute it by **calling** it.

To call a function, write the name of the function followed by two parantheses `()`.

```Rust
// Create a function
fn say_hello() {
  println!("Hello from a function!");
}

say_hello(); // Call the function
```

## Functions with Return Values

A function can also return a value.

Use the  `->`
symbol in the function header to show what type of value will be returned.

Inside the function, use the `return` keyword to send the value back:

```Rust
fn add(a: i32, b: i32) -> i32 {
  return a + b;
}

let sum = add(3, 4);
println!("Sum is: {}", sum);
```
