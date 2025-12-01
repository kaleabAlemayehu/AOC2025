use std::fs;
fn main(){
    let content = fs::read_to_string("./testfile.txt").expect("Something went wrong reading the file");
    let mut position = 50;
    let mut counter = 0;
    let cmds = content.split("\n").collect::<Vec<&str>>();
    for cmd in cmds{
        if cmd.trim().is_empty(){
            continue;
        }
        let direction = cmd.trim().chars().nth(0).unwrap();
        let mut distance = cmd.chars().skip(1).collect::<String>().parse::<i32>().unwrap();
        match direction{
            'L' => {
                if distance > 100{
                    distance = distance % 100
                }
                let result = position - distance;
                if result < 0 {
                    position = 100 + result;
                }else{
                    position = result;
                }
            },
            'R' => {

                if distance > 100{
                    distance = distance % 100
                }
                let result = position + distance;
                if result >= 100 {
                    position = result - 100;
                }else{
                    position = result;
                }
            }
            _ => {
                println!("Invalid direction {}", direction);
                return;
            } 
        }
        // println!("Distance: {} {}",direction,distance);
        // println!("Position: {}",position);
        if position == 0 {
            counter += 1;
            // println!("Counter: {}",counter);
        }
    }
    println!("Counter: {}",counter);
}
