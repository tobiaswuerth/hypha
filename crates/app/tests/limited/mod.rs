use std::error::Error;

use hypha_app::{Arguments, Call, POLICY, Setting, perform};

use crate::common::NOW;

pub fn limited(setting: &Setting, items: &[&str]) -> Result<(), Box<dyn Error>> {
    let wanted: Vec<String> = items.iter().map(|item| (*item).to_owned()).collect();
    let arguments = Arguments::default().with("set", wanted);
    perform(&POLICY, &Call::new(setting.clone(), NOW, 3, arguments))?;
    Ok(())
}
