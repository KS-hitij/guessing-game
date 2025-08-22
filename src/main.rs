use std::io;

use rand;

fn main() {
    let num:i8 = rand::random_range(0..100);
    println!("Welcome to the guess game built in rust!!!");
    loop {
        println!("Enter your guess");
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("Invalid number");
        let guess:i8 = match input.trim().parse() {
            Ok(n)=>n,
            Err(_)=>{
                println!("Invalid input. Please Enter a number.");
                continue;
            }
        };
        if guess==num {
            break;
        }else if guess>num {
            println!("Wrong Answer. Your guess is greater than the number");
        }else {
            println!("Wrong Answer. Your guess is smaller than the number");
        }
    }
    println!("Your answer is correct the number was: {}",num);
}
