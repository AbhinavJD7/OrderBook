use std::collections::BTreeMap;
use tokio::sync::mpsc;
use tokio::sync::oneshot;

#[derive(Debug,Clone,Copy,PartialEq,Eq,PartialOrd,Ord)]
pub enum Side{
    Bid, //Buy
    Ask, //Sell
}
#[derive(Debug,Clone,Default)]
pub struct Order{
    pub user_id:u64,
    pub user_name:String,
    pub price:u64, //in cents
    pub quantity:u64,
}
#[derive(Debug,Clone,Default)]
pub struct Orderbook{
    bids:BTreeMap<u64,Vec<Order>>, //key (u64) is price and Vec<Order> is the orders at that price
    asks:BTreeMap<u64,Vec<Order>>, 
}

impl Orderbook{
    pub fn new() -> Self{ // this is associated function often called as constructor in other languages
        Self::default() //Orderbook::new() it returns new instance of Orderbook
    }
    pub fn add_order(&mut self, side: Side, order: Order) { // this is like Orderbook.add_order() in java
        println!("Internal engine processing order: {:?}", order);
        let price = order.price;
        let target_book = match side{
            Side::Bid => &mut self.bids,
            Side::Ask => &mut self.asks,
        };
        target_book.entry(price) 
        .or_insert(vec![]) //here price is key
        .push(order);
    }
}

//The Communication Protocol.

#[derive(Debug)]
pub enum Command{
    //place an order
    CreateLimitOrder{
        side:Side,
        order:Order,
        resp:oneshot::Sender<bool>, // The sender wants a boolean back (true for success, false for fail)
    },
    GetOrderBook{
        resp:oneshot::Sender<String>, // the sender wants the string representation
    }
}

// The Actor / Engine Loop
// It takes ownership of the Receiver side of our mpsc channel

pub async fn run_engine(mut receiver:mpsc::Receiver<Command>){
    let mut orderbook = Orderbook::new();
    println!("Please tell me your order to be processed...");
    while let Some(command) = receiver.recv().await {
        match command{
            Command::CreateLimitOrder{side,order,resp} => {
                orderbook.add_order(side, order);
                let _ = resp.send(true);
            },
            Command::GetOrderBook { resp } => {
                let state_str = format!("{:?}", orderbook);
                let _ = resp.send(state_str);
            }
        }
    }   
        println!("Engine shutting down (no more senders).");
}

#[tokio::main] //normal main function in rust can't be async
async fn main(){
    //here tx is transmitter (sender) rx is receiver
    let (tx,rx) = mpsc::channel::<Command>(32);
    tokio::spawn(async move{
        run_engine(rx).await;
    });
    println!("--Orderbook API Started--");
    //mock user
    let my_order = Order {
        user_id: 1,
        user_name: "Abhinav".to_string(),
        price: 50000, // e.g., $500.00
        quantity: 2,
    };
    let (resp_tx , resp_rx) = oneshot::channel();

    let command = Command::CreateLimitOrder { 
        side: Side::Bid,
        order: my_order,
        resp: resp_tx,
    };
    println!("Sending order to the Orderbook engine");
    tx.send(command).await.unwrap();
    let result = resp_rx.await.unwrap();
    println!("Order succeded?:\n {}",result);

    //get order book state (optional)
    let(state_tx,state_rx) = oneshot::channel();
    tx.send(Command::GetOrderBook { resp: state_tx}).await.unwrap();

    let state  = state_rx.await.unwrap();
    println!("\n--Current Orderbook State--\n {}",state);
}