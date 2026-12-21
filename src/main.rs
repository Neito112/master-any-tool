use master_any_tool::*;
use std::time::Duration;
fn main(){let t=Tool::generate("save-dialog","dialog-open","press-save",&[("held1".into(),true)]);
 let mut l=Lease::new(t,Duration::from_secs(5));
 println!("fresh={:?}",l.act(State::Fresh("dialog-open".into())));
 println!("stale={:?}",l.act(State::Stale));
 l.cancel();println!("cancelled={:?}",l.act(State::Fresh("dialog-open".into())));
 println!("verify={}",verify("dialog-open",State::Fresh("saved".into()),"saved"));}
