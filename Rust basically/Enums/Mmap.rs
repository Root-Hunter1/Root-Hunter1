use std::fs::File;
use memmap2::Mmap;

fn main() -> std::io::Result<()> {
    let file = File::open("data.txt")?;
    
    // ফাইলটি কপি না করেই সরাসরি মেমোরিতে ম্যাপ করা হচ্ছে
    let mmap = unsafe { Mmap::map(&file)? };

    // এখন এটিকে সাধারণ বাইট স্লাইস (&[u8]) হিসেবে পড়া যাবে
    println!("প্রথম ১০ বাইট: {:?}", &mmap[0..10]);
    Ok(())
}
