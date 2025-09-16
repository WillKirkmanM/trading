use std::collections::VecDeque;

// Define a struct to hold the trading algorithm's state.
// This includes the price history and the position (long/short/none).
struct TradingAlgo {
    // A VecDeque is efficient for a sliding window of data.
    // It's a double-ended queue, which makes adding and removing elements from either end fast.
    price_history: VecDeque<f64>,
    short_window: usize,
    long_window: usize,
    position: Position,
}

// An enum to represent the current trading position.
#[derive(Debug, PartialEq, Eq)]
enum Position {
    None,
    Long,
    Short,
}

impl TradingAlgo {
    // Constructor to create a new TradingAlgo instance.
    fn new(short_window: usize, long_window: usize) -> Self {
        Self {
            price_history: VecDeque::new(),
            short_window,
            long_window,
            position: Position::None,
        }
    }

    // This is the core function that processes new price data.
    fn process_new_price(&mut self, price: f64) {
        // Add the new price to the history.
        self.price_history.push_back(price);

        // We need at least enough data for the long-term moving average.
        if self.price_history.len() < self.long_window {
            return;
        }

        // Keep the price history at a fixed size to save memory.
        if self.price_history.len() > self.long_window {
            self.price_history.pop_front();
        }

        // Calculate the moving averages.
        let short_ma = self.calculate_moving_average(self.short_window);
        let long_ma = self.calculate_moving_average(self.long_window);

        // Check for trading signals.
        self.check_signals(short_ma, long_ma);

        println!(
            "Price: ${:<8} | Short MA: ${:<8.2} | Long MA: ${:<8.2} | Position: {:?}",
            price, short_ma, long_ma, self.position
        );
    }

    // Helper method to calculate a moving average.
    fn calculate_moving_average(&self, window: usize) -> f64 {
        let sum: f64 = self
            .price_history
            .iter()
            .rev() // Start from the most recent prices
            .take(window) // Take the number of prices in the window
            .sum();
        sum / window as f64
    }

    // Logic to check for buy and sell signals based on the MAs.
    fn check_signals(&mut self, short_ma: f64, long_ma: f64) {
        if short_ma > long_ma && self.position != Position::Long {
            // Crossover to the upside: buy signal! 📈
            println!("\n🚀 BUY SIGNAL: Short MA crossed above Long MA! 🚀\n");
            self.position = Position::Long;
            // This is where you would buy.
        } else if short_ma < long_ma && self.position != Position::Short {
            // Crossover to the downside: sell signal! 📉
            println!("\n💔 SELL SIGNAL: Short MA crossed below Long MA! 💔\n");
            self.position = Position::Short;
            // This is where you would sell.
        }
    }
}

fn main() {
    // Initialise the trading algorithm with a 5-period short MA and a 10-period long MA.
    let mut algo = TradingAlgo::new(5, 10);

    // Simulate a stream of prices.
    let prices = vec![
        10.0, 10.1, 10.2, 10.3, 10.4, 10.5, 10.6, 10.7, 10.8, 10.9, 11.0, 10.9, 10.8, 10.7, 10.6,
        10.5, 10.4, 10.3, 10.2, 10.1, 10.0, 9.9, 9.8, 9.7, 9.6, 9.5, 9.4, 9.3, 9.2, 9.1, 9.0,
    ];

    for price in prices {
        algo.process_new_price(price);
    }
}