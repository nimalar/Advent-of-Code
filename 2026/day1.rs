use std::env;
use std::fs::read_to_string;
use std::collections::HashMap;

fn main() 
{
    let contents = read_to_string(env::args().nth(1).unwrap()).expect("something went wrong reading the file");	
    let mut values: HashMap<i32, i32> = HashMap::new();
	
    for row in contents.lines()
    {
        let amount = values.entry(row.parse().unwrap()).or_insert(0);
        *amount += 1;
    }

    let mut ordered = values.iter().collect::<Vec<_>>();
    ordered.sort_by_key(|entry| entry.1);
    let length = ordered.len();

    println!("First star: {}", ordered[length - 1].0 * ordered[length - 2].0 * ordered[length - 3].0);
    println!("Second star: {}", ordered[0].0 * ordered[1].0 * ordered[2].0);
}
