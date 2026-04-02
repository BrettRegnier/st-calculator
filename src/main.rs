#![no_std]
#![no_main]

use defmt::info;
use defmt_rtt as _;
use embassy_executor::Spawner;
use embassy_stm32::gpio::{Input, Output, Pull};
use panic_probe as _;

#[embassy_executor::main]
fn main() {
    println!("Hello, world!");
}
