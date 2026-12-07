pub enum Surpress {
    Yes,
    No
}

pub fn unsurpress_run(callback: fn(), surpress: Surpress) {
    match surpress {
        Surpress::Yes => {}
        Surpress::No => callback()
    }
}
