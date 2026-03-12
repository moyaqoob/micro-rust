
#[derive(Debug)]
struct Args{
    name:String,
    age:u32,
}

fn parse()->Result<Args,String>{
   let mut args  = std::env::args().skip(1);

   let name = args.next().ok_or("missing name")?;
   let age = args.next().ok_or("missing age")?.parse::<u32>().map_err(|_| "age must be number".to_string())?;

   Ok(Args{name,age})
}



fn main(){
    let args = parse().unwrap();
    print!("{:?}",args)
}
// 1. Read command line arguments from the OS
// 2. Build a CLI definition from your struct
// 3. Parse arguments
// 4. Validate them
// 5. Convert them into the struct
// 6. Return the struct