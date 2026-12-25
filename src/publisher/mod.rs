pub mod platform;
pub mod providers;
pub mod orchestrator;

pub(crate) fn retry<F, T>(mut f: F) -> Result<T, String>
where
    F: FnMut() -> Result<T, String>,
{
    let mut last = String::new();
    for attempt in 0..3 {
        match f() {
            Ok(x) => return Ok(x),
            Err(e) => {
                last = e;
                if attempt < 2 {
                    std::thread::sleep(std::time::Duration::from_secs(1 << attempt));
                }
            }
        }
    }
    Err(last)
}
