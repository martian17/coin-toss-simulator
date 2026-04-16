use slint::{ModelRc, VecModel};
// use rand;
use rand::RngExt;

#[cfg(target_arch = "wasm32")]
use wasm_bindgen::prelude::*;

slint::include_modules!();

fn ui() -> MainWindow {
    let ui = MainWindow::new().unwrap();
    let ui_handle = ui.as_weak();
    let mut cnt1: i32 = 0;
    let mut n_coins: i32 = 20;
    let mut histogram: Vec<i32> = vec![0; (n_coins + 1) as usize];
    let mut rng = rand::rng();
    ui.on_coin_toss_x(move |cnt: i32| {
        for _ in 0..cnt {
            let mut round_sum: usize = 0;
            for _ in 0..n_coins {
                if rng.random_bool(0.5) {
                    round_sum += 1;
                }
            }
            histogram[round_sum] += 1;
        }
        println!("{:?}", histogram);
        cnt1 += cnt;
        let ui = ui_handle.unwrap();
        let max = histogram.iter().max().unwrap().clone();
        let heights = histogram.iter().map(|cnt| {
            return (cnt.clone() as f32) / (max as f32);
        }).collect::<Vec<f32>>();

        println!("{:?}", heights);
        ui.set_values(ModelRc::new(VecModel::from(heights)));
    });
    ui
}

#[cfg_attr(target_arch = "wasm32", wasm_bindgen(start))]
pub fn main() {
    let ui = ui();
    ui.run().unwrap();
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(android_app: slint::android::AndroidApp) {
    slint::android::init(android_app).unwrap();
    let ui = ui();
    MaterialWindowAdapter::get(&ui).set_disable_hover(true);
    ui.run().unwrap();
}
