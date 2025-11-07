use embassy_executor::{Executor, Spawner};
use embassy_net::{Config, StackResources};
use embassy_net_tuntap::TunTapDevice;
use log::info;
use rand_core::{OsRng, TryRngCore};
use static_cell::StaticCell;

#[embassy_executor::task]
async fn net_task(mut runner: embassy_net::Runner<'static, TunTapDevice>) -> ! {
    runner.run().await
}

#[embassy_executor::task]
async fn main_task(spawner: Spawner) {
    let device = TunTapDevice::new("utun0").unwrap();

    let mut seed = [0; 8];
    OsRng.try_fill_bytes(&mut seed).unwrap();
    let seed = u64::from_le_bytes(seed);

    static RESOURCES: StaticCell<StackResources<3> > = StaticCell::new();
    let (stack, runner) = embassy_net::new(device, Config::dhcpv4(Default::default()), RESOURCES.init(StackResources::new()), seed);

    spawner.spawn(net_task(runner)).unwrap();

    info!("Waiting for DHCP...");
    stack.wait_config_up().await;
    info!("DHCP: {}", stack.config_v4().unwrap().address);
}

static EXECUTOR: StaticCell<Executor> = StaticCell::new();
fn main() {
    env_logger::builder()
        .filter_level(log::LevelFilter::Debug)
        .filter_module("async_io", log::LevelFilter::Info)
        .format_timestamp_nanos()
        .init();

    let executor = EXECUTOR.init(Executor::new());
    executor.run(|spawn| {
        spawn.spawn(main_task(spawn)).unwrap();
    });
}