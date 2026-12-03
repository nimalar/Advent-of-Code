use std::env;
use std::fs::read_to_string;

fn calculate_distance(orders: &Vec<char>) -> usize
{
    let waypoints:Vec<char> = "roygbv".chars().collect();
    let mut index = 0;
    let mut distance = 0;

    for i in 0..orders.len()
    {
        let new_index = waypoints.iter().position(|&r| r == orders[i]).unwrap();
        if new_index > index
        {
            distance += new_index - index;
        }
        else
        {
            distance += waypoints.len() - index + new_index;
        }
        index = new_index;
    }
    return distance;
}

fn main() 
{
    let contents = read_to_string(env::args().nth(1).unwrap()).expect("something went wrong reading the file");
    let orders:Vec<char> = contents.chars().collect();
    let mut longer_orders:Vec<char> = contents.chars().collect();

    longer_orders.sort_by_key(|&c| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => 6,
    });

    println!("First star: {}", calculate_distance(&orders));
    println!("Second star: {}", calculate_distance(&longer_orders));
}
