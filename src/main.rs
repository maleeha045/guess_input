use std::io;

use rand::Rng;
use std::cmp::Ordering;
fn main(){
    println!("think of a number");
    let secret = rand::thread_rng().gen_range(1..=100);
   loop{ 
println!("please enter the guess:");

let mut guess = String::new();
io::stdin()
.read_line(&mut guess)
.expect("failed to read count");

let guess: u32 = match guess.trim().parse(){
    Ok(num) => num,
    Err(_) => continue,
};
match guess.cmp(&secret){
    Ordering::Less => println!("Too Small"),
    Ordering::Greater => println!("Too big"),
    Ordering::Equal => {
        println!("you win!");
        break;
    }
}
   }
println!("secret is {secret}");
}