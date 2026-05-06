fn main() { 
    christmas() 
}

fn christmas() {
    
    println!("On the 1st day of Christmas 
    my true love sent to me, a partridge in a
    pear tree.");
    
    let mut count = 2u32;
    
    loop {
          
        println!("On the {}{} day of Christmas my true love sent to me...",
        count,
        match count {
            2 => "nd",
            3 => "rd",
            _ => "th",
        }
        );
        
        let mut gift = count;
        
        while gift != 0 {
            
            let gift_count = gift;
                
            if gift >= 2 && gift != 5 {
                println!("{gift_count}");
            }
                
         match gift {
             12 => println!("drummers drumming,"),
             11 => println!("pipers piping,"),
             10 => println!("lords a-leaping,"),
             9 => println!("ladies dancing,"),
             8 => println!("maids a-milking,"),
             7 => println!("swans a-swimming, "),
             6 => println!("geese a-laying,"),
             5 => println!("FIVE GOLDEN RINGS!,"),
             4 => println!("calling birds,"),
             3 => println!("French hens,"),
             2 => println!("turtle doves,"),
             _ => println!("And a partridge 
             in a pear tree."),
         }
                
            gift -=1;
        }
            
        if count == 12 {
            return
        }
            
        count +=1;
    }
}



/* ALTERNATIVE
 



 fn christmas_using_for_loop() {
    // Verse 1 is special (no countdown)
    println!("On the 1st day of Christmas");
    println!("my true love sent to me");
    println!("A partridge in a pear tree.\n");

    // Days 2 through 12
    for day in 2..=12 {
        // Print the opening line
        println!("On the {}{} day of Christmas", 
            day,
            match day {
                2 => "nd",
                3 => "rd",
                _ => "th",
            }
        );
        println!("my true love sent to me...");

        // Countdown from 'day' down to 2
        let mut gift = day;
        while gift >= 2 {
            match gift {
                12 => println!("Twelve drummers drumming"),
                11 => println!("Eleven pipers piping"),
                10 => println!("Ten lords a-leaping"),
                9  => println!("Nine ladies dancing"),
                8  => println!("Eight maids a-milking"),
                7  => println!("Seven swans a-swimming"),
                6  => println!("Six geese a-laying"),
                5  => println!("Five golden rings"),
                4  => println!("Four calling birds"),
                3  => println!("Three French hens"),
                2  => println!("Two turtle doves"),
                _  => (), // never happens here
            }
            gift -= 1;
        }

        // End the verse
        println!("And a partridge in a pear tree.\n");
    }
}




 */
