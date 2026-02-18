#[repr(align(64))]
#[allow(dead_code)]
struct A(u8);

#[allow(dead_code)]
struct B(u8);

fn main() {
    let a = A(1);
    let b = B(1);
    
    // gives the numeric address of a variable
    // gets the reference to a, converts the reference to a raw pointer
    // then converts the raw pointer into a usize (int) so it can be modded
    let addr_a = &a as *const _ as usize;
    let addr_b = &b as *const _ as usize;

    println!("A addr % 64 = {}", addr_a % 64);
    println!("B addr % 64 = {}", addr_b % 64);
}