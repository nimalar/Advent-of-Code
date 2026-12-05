use std::env;
use std::fs::read_to_string;

fn calculate_straight_squares(map: &Vec<Vec<char>>) -> usize
{
    let mut squares = 0;
    for i in 0..map.len()
    {
        for j in 0..map[i].len()
        {
            if map[i][j] == '#'
            {
                for k in 1..map.len() - i
                {
                    if j + k < map[i].len() && map[i + k][j] == '#' && map[i][j + k] == '#' && map[i + k][j + k] == '#'
                    {
                        squares += 1;
                    }
                }
            }
        }
    }
    return squares;
}

fn calculate_rotated_squares(map: &Vec<Vec<char>>) -> usize
{
    let mut squares = 0;
    for i in 0..map.len()
    {
        for j in 0..map[i].len()
        {
            if map[i][j] == '#'
            {
                for k in 1..map.len() - i
                {
                    for l in 0..map[i].len() - j
                    {
                        if i >= l && j + k < map[i].len() && i + k - l < map.len() && j + k + l < map[i].len() && 
                        map[i + k][j + l] == '#' && map[i - l][j + k] == '#' && map[i + k - l][j + k + l] == '#'
                        {
                            squares += 1;
                        }
                    }
                }
            }
        }
    }
    return squares;
}

fn main() 
{
    let contents = read_to_string(env::args().nth(1).unwrap()).expect("something went wrong reading the file");	
    let mut map:Vec<Vec<char>> = Vec::new();

    for line in contents.lines()
    {
        let row:Vec<char> = line.chars().collect();
        map.push(row);
    }

    println!("First star: {}", calculate_straight_squares(&map));
    println!("Second star: {}", calculate_rotated_squares(&map));
}
