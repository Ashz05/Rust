use std::hash::Hash;
use std::{range, vec};
use std::collections::HashMap;
/*
Data Structures: 
in Rust, Data structures are used to store and organize values. 
rust provides many built-in data structures. Each is used to handle data in different ways

some of the most common are: 
1. array 
2. vector 
3. tuple 
4. hashmap 
*/
fn main(){
    //Arrays: 
    /*
    An Arrays in Rust is a  fixed-size list of values, all of the same type 
    you cannot grow or shrink an array after it's created. 
    to access an array element, refer to its index number. 
    */

    let mut fruits = ["apple","banana","orange"]; //same datatype should be present; 
    for i in 0..fruits.len(){
        println!("{}",fruits[i]);
    }

    //once the array is created , we can't change it. 
    fruits[2] = "Margo"; //we can change the existing value, but can't add new values //make sure the varible which has array is mutable if you want to change the existing value 

    for i in 0..fruits.len(){
        println!("{}",fruits[i]);
    }

    //Vectors: 
    //A vector is a resizable array. unlike regular arrays, vectors can grow or shrink in size 

    let mut vegetables= vec!["potato","carrot"];

    vegetables.push("raddish"); // value can be inserted or deleted 
    vegetables.remove(1); // value carrot is removed 
    for i in 0..vegetables.len(){
        println!("{}", vegetables[i]);
    }

    //Tuples 
    //A tuples can hold multiple value of different datatype. It's usefull when grouping different types together;

    let person = ("Jhon",30,true);
    println!("Name: {}",person.0);
    println!("Age: {}",person.1);
    println!("isEmployeed: {}",person.2);

    //HashMaps;
    
    //A HashMap stores key-value pairs.It lets you look up avalue using a key. 
    //to use Hashmap, you must import it from the standard library. 
    let mut capital_cities = HashMap::new();
    capital_cities.insert("France", "Paris");
    capital_cities.insert("Japan", "Tokyo");
    capital_cities.insert("U.S.A", "Washington DC");

    println!("Capitals city Japan, is {}", capital_cities["Japan"])

}