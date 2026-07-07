use std::io; 
use rand::RngExt; 
use std::mem; 



fn print_board(board:&Vec<Vec<u32>>) {
    println!("+------+------+------+------+"); 
    for row in board { 
        for col in row {
            if *col == 0 {
                print!("|{:^6}","."); 
            } else {
                print!("|{:^6}",col); 
            }
        }
        println!("|"); 
        println!("+------+------+------+------+");
    }
}

fn shift_left(board:& mut Vec<Vec<u32>>) {
    let mut already_merged: Vec<Vec<u32>> = vec![vec![0;4];4]; 
    for i in 0..4 {
        for j in 0..4 {
            if board[i][j] != 0 {
                let mut nj = j; 
                loop {
                    if nj == 0 {break;} 
                    if board[i][nj-1] == 0 {nj-=1 as usize; continue;} 
                    if board[i][nj-1] != board[i][j] {break;} 
                    if already_merged[i][nj-1]==1 {break;} 
                    nj-=1 as usize; break; 
                }
                if j==nj || board[i][nj]==0 {
                    let tmp = board[i][nj]; 
                    board[i][nj] = board[i][j]; 
                    board[i][j] = tmp; 
                    //mem::swap(&mut board[i][nj], &mut board[i][j]); 
                    continue; 
                } 
                assert!(board[i][nj]==board[i][j] && nj!=j && already_merged[i][nj]==0); 
                board[i][nj] *= 2; 
                already_merged[i][nj] = 1; 
                board[i][j] = 0; 
            }
        }
    }
}       

fn shift_right(board:& mut Vec<Vec<u32>>) {
    let mut already_merged: Vec<Vec<u32>> = vec![vec![0;4];4]; 
    for i in 0..4 {
        for j in (0..4).rev() {
            if board[i][j] != 0 {
                let mut nj = j; 
                loop {
                    if nj == 3 {break;} 
                    if board[i][nj+1] == 0 {nj+=1 as usize; continue;} 
                    if board[i][nj+1] != board[i][j] {break;} 
                    if already_merged[i][nj+1]==1 {break;} 
                    nj+=1 as usize; break; 
                }
                if j==nj || board[i][nj]==0 {
                    let tmp = board[i][nj]; 
                    board[i][nj] = board[i][j]; 
                    board[i][j] = tmp; 
                    //mem::swap(&mut board[i][nj], &mut board[i][j]); 
                    continue; 
                } 
                assert!(board[i][nj]==board[i][j] && nj!=j && already_merged[i][nj]==0); 
                board[i][nj] *= 2; 
                already_merged[i][nj] = 1; 
                board[i][j] = 0; 
            }
        }
    }
}

fn shift_down(board:& mut Vec<Vec<u32>>) {
    let mut already_merged: Vec<Vec<u32>> = vec![vec![0;4];4]; 
    for i in (0..4).rev() {
        for j in 0..4 {
            if board[i][j] != 0 {
                let mut ni = i; 
                loop {
                    if ni == 3 {break;} 
                    if board[ni+1][j] == 0 {ni+=1 as usize; continue;} 
                    if board[ni+1][j] != board[i][j] {break;} 
                    if already_merged[ni+1][j]==1 {break;} 
                    ni+=1 as usize; break; 
                }
                if i==ni || board[ni][j]==0 {
                    let tmp = board[ni][j]; 
                    board[ni][j] = board[i][j]; 
                    board[i][j] = tmp; 
                    //mem::swap(&mut board[i][nj], &mut board[i][j]); 
                    continue; 
                } 
                assert!(board[ni][j]==board[i][j] && ni!=i && already_merged[ni][j]==0); 
                board[ni][j] *= 2; 
                already_merged[ni][j] = 1; 
                board[i][j] = 0; 
            }
        }
    }
}

fn shift_up(board:& mut Vec<Vec<u32>>) {
    let mut already_merged: Vec<Vec<u32>> = vec![vec![0;4];4]; 
    for i in 0..4 {
        for j in 0..4 {
            if board[i][j] != 0 {
                let mut ni = i; 
                loop {
                    if ni == 0 {break;} 
                    if board[ni-1][j] == 0 {ni-=1 as usize; continue;} 
                    if board[ni-1][j] != board[i][j] {break;} 
                    if already_merged[ni-1][j]==1 {break;} 
                    ni-=1 as usize; break; 
                }
                if i==ni || board[ni][j]==0 {
                    let tmp = board[ni][j]; 
                    board[ni][j] = board[i][j]; 
                    board[i][j] = tmp; 
                    //mem::swap(&mut board[i][nj], &mut board[i][j]); 
                    continue; 
                } 
                assert!(board[ni][j]==board[i][j] && ni!=i && already_merged[ni][j]==0); 
                board[ni][j] *= 2; 
                already_merged[ni][j] = 1; 
                board[i][j] = 0; 
            }
        }
    }
}

fn main() {
    let mut board: Vec<Vec<u32>> = vec![vec![0;4];4]; 
    board[0][0] = 0; 
    //print_board(&board); 
    let mut rng = rand::rng(); 

    loop {
        // 빈칸을 찾아서 2 또는 4를 넣는다. + 보드를 출력한다 

        // 빈칸 찾기 
        let mut blank_space: Vec<(u32,u32)> = vec![]; 
        for i in 0..4 {
            for j in 0..4 {
                if board[i][j] == 0 {
                    blank_space.push((i.try_into().unwrap(),j.try_into().unwrap())); 
                }
            }
        }
        if blank_space.is_empty() {
            // 인접한 같은 칸이 없는지 확인하기 
            let dxdy: Vec<(i32,i32)> = vec![(-1,0),(1,0),(0,-1),(0,1)]; 
            let mut not_finished = 0; 
            for i in 0..4 {
                for j in 0..4 {
                    for k in 0..4 {
                        let (dx,dy) = dxdy[k]; 
                        let ni = i as i32 + dx; 
                        let nj = j as i32 + dy; 
                        if ni >=0 && ni<4 && nj>=0 && nj < 4 && board[i][j]==board[ni as usize][nj as usize]{
                            not_finished = 1; 
                        }
                    }
                }
            }
            if not_finished==0 {
                print_board(&board); 
                println!("Game Finish."); 
                break; 
            }
        }
        // 랜덤 빈칸 찾기 
        else {
            let random_idx = rng.random_range(0..blank_space.len()); 
            //println!("{}", random_idx); 
            let (ri,rj) = blank_space[random_idx]; 
            let new_value = match rng.random_range(0..10){
                0..9 => 2, 
                _ => 4 
            }; 
            board[ri as usize][rj as usize] = new_value; 
        }
        
        print_board(&board); 
        
        // 왼오아래위 방향키를 묻는다 
        let mut dir : u32; 
        loop {
            println!("Next move wasd?"); 
            let mut buffer = String::new(); 
            io::stdin().read_line(&mut buffer).unwrap(); 
            let key = buffer.as_str().trim().chars().next().unwrap().to_ascii_uppercase(); 
            dir = match key {
                'W' => 0, 
                'A' => 1, 
                'S' => 2, 
                'D' => 3, 
                _ => 4
            }; 
            if dir != 4{
                break; 
            }
            println!("")
        }

        //println!("dir is {}",dir); 
        // 방향키대로 움직이고 보드를 업데이트 한다/ 
        match dir {
            0 => {shift_up(&mut board);},
            1 => {shift_left(&mut board);},
            2 => {shift_down(&mut board);},
            3 => {shift_right(&mut board);},
            _ => {panic!("dir Error occured.");} 
        }
    }
}