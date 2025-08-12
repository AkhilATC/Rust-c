use std::io;
use std::cmp::Ordering;
//use rand::Rng;


fn main() {
    //println!("Hello,Please provide a number");
    let mut variable = 10;
    let variable2 = 20;
    match variable.cmp(&variable2){
        Ordering::Less => println!("LessThan");
    }
    //let s = rand::thread_rng().gen_range(1..=100);
    //io::stdin().read_line(&mut variable).expect("Sorry");
    //println!("You got Number {variable}");


}
