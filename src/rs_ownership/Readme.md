
## Ownership

Rust uses "ownership" to manage memory in a safe way.

Every value in Rust has an  **owner** . The owner is usually a variable.

---

## Ownership Rules

* Each value has one owner
* When the owner goes out of scope, the value is deleted
* You can only have one owner at a time, unless you borrow it (covered in the next chapter)

---

## Basic Ownership Example

In this example, `a` owns the string. Then we move it to ` b`:

### Example

```Rust

let a = String::from("Hello");
let b = a;  
println!("{}", a); Error: a no longer owns the value
println!("{}", b); Ok: b now owns the value
```


When we assign `a` to ` b`, the ownership  **moves** . This means only `b` can use the value now, because `a` is no longer valid.

But simple types like numbers, characters and booleans are  **copied** , not
moved.

This means you can still use the original variable after assigning it to
another:

### Example

```Rust
let a = 5;
let b = a;
println!("a = {}", a);  // Works** 
println!("b = {}", b);  // Works
```


Here, `a` is **copied** into `b`,
not moved, so you can still use `b`.
