//! The code sample from the README.

use who_fic_fake::{Fake, FakeError, Kind};

fn main() -> Result<(), FakeError> {
    let mut fake = Fake::from_seed(42);
    for record in fake.records(Kind::Icd11, 3)? {
        println!("{}\t{}", record.code(), record.title());
    }
    Ok(())
}
