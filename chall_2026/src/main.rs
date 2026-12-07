use crate::config::Surpress;

mod config;
mod dusty_shed_01;
mod fulminating_farmland_02;

fn main() {
    config::unsurpress_run(dusty_shed_01::test_case, Surpress::Yes);
    config::unsurpress_run(fulminating_farmland_02::test_case, Surpress::No);
}
