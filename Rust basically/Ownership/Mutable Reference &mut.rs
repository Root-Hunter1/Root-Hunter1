fn main() {
   let mut s1 = String::from("Hello");
   let s2 = &mut s1; // 2. Borrowed with permission to modify (&mut)
   s2.push_str(", World");  // 3. Adding new text to the original text using s2

   println!("Argument: {}", s1); //output: Hellow, World
}
