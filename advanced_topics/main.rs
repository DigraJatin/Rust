// Advanced Topics in Rust
use std::cell::RefCell;
use std::rc::Rc;

fn main() {
    // Box: heap allocation
    let b = Box::new(5);
    println!("Boxed value: {}", b);

    // Rc: reference-counted pointer
    let rc = Rc::new(String::from("hello"));
    let rc2 = Rc::clone(&rc);
    println!("Rc count: {}", Rc::strong_count(&rc));

    // RefCell: interior mutability
    let data = RefCell::new(42);
    *data.borrow_mut() += 1;
    println!("RefCell: {}", data.borrow());

    // Macros
    my_macro!("Rust macro!");

    // Unsafe code (rarely needed)
    unsafe {
        dangerous();
    }
}

// Macro definition
macro_rules! my_macro {
    ($msg:expr) => {
        println!("Macro says: {}", $msg);
    };
}

// Unsafe function
unsafe fn dangerous() {
    println!("Called unsafe function");
}
