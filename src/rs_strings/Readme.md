# String: 

There are two main types of strings in Rust:

* `&str` - is called "string slices", and is used for fixed text like `"Hello"`
* `String` - used when you need a string that can change

we will mostly work with the `String` type because it is more flexible and can be changed over time.

```Rust
 let text1 = "Hello World".to_string(); 
 let text2 = String::from("Hello World"); 
```

see the code snippet file (rs_string.rs) to get more info about string.
