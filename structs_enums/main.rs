// Structs and Enums in Rust
fn main() {
    // Struct with named fields
    let user = User {
        username: String::from("alice"),
        active: true,
        sign_in_count: 1,
    };
    println!("user: {} active: {}", user.username, user.active);

    // Tuple struct
    let color = Color(255, 0, 0);
    println!("color: {} {} {}", color.0, color.1, color.2);

    // Unit struct
    let _unit = Unit;

    // Enum
    let msg = Message::Write(String::from("hello"));
    process_message(msg);

    // Option type (Some or None)
    let maybe_num = Some(42);
    match maybe_num {
        Some(n) => println!("maybe_num = {}", n),
        None => println!("maybe_num is None"),
    }

    // Result type (Ok or Err)
    let res: Result<i32, &str> = divide(10, 2);
    match res {
        Ok(val) => println!("10 / 2 = {}", val),
        Err(e) => println!("Error: {}", e),
    }
}

struct User {
    username: String,
    active: bool,
    sign_in_count: u64,
}

struct Color(u8, u8, u8); // tuple struct
struct Unit; // unit struct

enum Message {
    Quit,
    Move { x: i32, y: i32 },
    Write(String),
}

fn process_message(msg: Message) {
    match msg {
        Message::Quit => println!("Quit"),
        Message::Move { x, y } => println!("Move to {}, {}", x, y),
        Message::Write(text) => println!("Write: {}", text),
    }
}

fn divide(a: i32, b: i32) -> Result<i32, &'static str> {
    if b == 0 {
        Err("division by zero")
    } else {
        Ok(a / b)
    }
}
