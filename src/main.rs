use std::io::{self, Write};

fn main() {
  loop {  // Infinite In/Out Cycle
    print!("claudinho@csh$ > ");
    io::stdout().flush().unwrap(); // Flushing stdout to display prompt immediately
  
    // Reading from input
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
  
    let input = input.trim();

    if input == "exit" || input.is_empty() {
      break;
    }
  
    println!("Command: {:?}", input);
  }
}
