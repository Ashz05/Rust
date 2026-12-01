//Arrays:
//Arrays can be used to store multiple values in a single variables, instead of declaring sepearte variables for each value; 

fn even_numbers(){
    let num_list = [1,2,3,4,5,6,7,8,9,10];
    let mut even_list: Vec<i32> = vec![];

    for i in 0..num_list.len(){
        if num_list[i] % 2 == 0{
            even_list.push(num_list[i]);
        }
    }
    println!("{:?}",even_list);
}
fn main(){
    //Create an array: 
    let mut  numbers = [1,2,3,4,5];

    //Access array elements: 
    println!("The first number in an array is: {}",numbers[0]); //access based on index values [0].[1]....(make sure that the index values are under the length of the array)
    // println!("The last number in an array is: {}",numbers[5]); //throws error 

    //change array values: 
    numbers[0] = 11; //make sure the variable of the arrays is mutable 
    
    for i in  0..numbers.len(){
        println!("{}",numbers[i]); // as you can see the first index value: 0 is changed! 
    } 

    //Array length;
    let mut length = numbers.len();
    println!("The length of the array is: {}",length);

    //print an entire array:
    println!("{:?}",numbers);

    //loop through an array: 
    let fruits = ["apple", "banana", "orange"];
    for fruit in fruits {
        println!("I like {}.", fruit);
    }
    even_numbers();
}
