use std::io;
fn main(){
      loop{
          print!("enter if loop wants to break enter 5 otherwise loop will run to infinte time \n ");
          let mut intro=String::new();
    io::stdin().read_line(&mut intro).expect("failed");
   let choose:i32 =intro.trim().parse().expect("failed");
    if choose==5{
        break;
    }else{
    print!("lets make our own calculator in rust as a beginner\n");
    print!("1.add\n2.sub\n3.multi\n");
    print!("enter the choice\n");
    let mut choices=String::new();
io::stdin().read_line(&mut choices).expect("number\n");
    let choice=choices.trim().parse().expect("something wrong\n");
    let mut x=String::new();
    print!("enter the number 1\n");
    io::stdin().read_line(&mut x).expect("failed");
    let number1: i32=x.trim().parse().expect("number");
    let mut y=String::new();
    println!("enter the number 2");
    io::stdin().read_line(&mut y).expect("failed");
    let number2:i32=y.trim().parse().expect("number");
    let result;
    match choice {
        1=>{
            result=add(number1,number2);
                      println!("the result of + :{}",result);
        }
        2=>{
           result =sub(number1,number2);
                println!("the result of :{}",result);
        }
        3=>{
          result=multi(number1,number2);
                println!("the result of :{}",result);
        }
        _=>{print!("something else");
    }
    }
    }
      }
}
fn add(x: i32,y: i32)-> i32{
x+y
}
fn sub(x:i32,y:i32)->i32{
    x-y
}
fn multi(x:i32,y:i32)->i32{
    x*y
}
