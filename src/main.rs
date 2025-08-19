use std::io ; // import standard input/output lib.

fn main() {
    println!("Hey, welcome to Rsut-calclator!");
    println!("Enter your math as follows <first number> <operation> <second number> . Eg:- 5 * 8");
    println!("Type exit to stop the calculator");

    loop { 
        let mut user_input = String::new(); //heap
        io::stdin().read_line(&mut user_input).expect("Invalid!");
        let user_input = user_input.trim();

        if user_input == "EXIT"|| user_input == "exit" {
            
            println!("Thanks, see you later.");
            break;
        };
        let parts: Vec<&str> = user_input.split_whitespace().collect();
        if parts.len() !=3 {
           println!("Your input is not in the correct format. The correct format is like 5 * 8");
           continue;
        }
        let a: f32 = match parts[0].parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input!. Enter a valid number: {}", parts[0]);
                continue;
            }
                
        };
        let b: f32 = match parts[2].parse(){
            Ok(num) => num,
            Err(_) => {
                println!("Invalid input!> Enter a valid number: {}", parts[2]);
                continue;
            }
        };
            
        let result = match parts[1]{
            "+" => a + b,
            "-" => a - b,
            "*" => a * b,
            "/" => {
                if b != 0.0 {
                    a/b 
                } else {
                    println!("Division by zero is not possible :{}", parts[2]);
                    continue;
                }

            }
            _ => {
                println!("Invalid operation: {}", parts[1]);
                continue;
            }
        };

        println!("Result: {}", result);
        



    }
}