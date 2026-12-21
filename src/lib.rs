//! Learn a tool -> generate a reusable reflex tool.
//! Sensor returns raw state with TTL, never inference.
//! Stale/missing/unknown state => zero action.
//! Tool lease can be cancelled/replaced instantly.
//! Verifier only trusts fresh state. Held-out gate before trust.
use std::time::{Duration,Instant};
#[derive(Clone,Debug,PartialEq)] pub enum State<T>{Fresh(T),Stale,Unknown}
#[derive(Clone,Debug)] pub struct SensorReading<T>{pub value:T,pub at:Instant,pub ttl:Duration}
impl<T:Clone> SensorReading<T>{pub fn state(&self,now:Instant)->State<T>{if now.duration_since(self.at)<=self.ttl{State::Fresh(self.value.clone())}else{State::Stale}}}
#[derive(Clone,Debug,PartialEq)] pub enum Action{Run(String),Noop}
#[derive(Clone,Debug)] pub struct Tool{pub name:String,pub trigger:String,pub action:String,pub held_out_passed:bool}
impl Tool{
 pub fn generate(name:&str,learned_trigger:&str,learned_action:&str,held_out:&[(String,bool)])->Self{
  let passed=!held_out.is_empty()&&held_out.iter().all(|(_,ok)|*ok);
  Self{name:name.into(),trigger:learned_trigger.into(),action:learned_action.into(),held_out_passed:passed}}
 pub fn decide(&self,s:State<String>)->Action{
  if !self.held_out_passed{return Action::Noop}
  match s{State::Fresh(v) if v==self.trigger=>Action::Run(self.action.clone()),_=>Action::Noop}}
}
#[derive(Debug)] pub struct Lease{pub tool:Tool,pub deadline:Instant,pub cancelled:bool}
impl Lease{
 pub fn new(tool:Tool,ttl:Duration)->Self{Self{tool,deadline:Instant::now()+ttl,cancelled:false}}
 pub fn cancel(&mut self){self.cancelled=true}
 pub fn replace(&mut self,tool:Tool,ttl:Duration){self.tool=tool;self.deadline=Instant::now()+ttl;self.cancelled=false}
 pub fn act(&self,s:State<String>)->Action{if self.cancelled||Instant::now()>self.deadline{Action::Noop}else{self.tool.decide(s)}}
}
pub fn verify(before:&str,after:State<String>,expected:&str)->bool{
 matches!(after,State::Fresh(v) if v==expected&&v!=before)}
#[cfg(test)] mod tests{use super::*;
 fn tool()->Tool{Tool::generate("save","dialog-open","press-save",&[("case1".into(),true),("hard".into(),true)])}
 #[test] fn fresh_triggers(){assert_eq!(tool().decide(State::Fresh("dialog-open".into())),Action::Run("press-save".into()))}
 #[test] fn stale_unknown_noop(){assert_eq!(tool().decide(State::Stale),Action::Noop);assert_eq!(tool().decide(State::Unknown),Action::Noop)}
 #[test] fn held_out_gate(){let t=Tool::generate("x","a","b",&[("h".into(),false)]);assert_eq!(t.decide(State::Fresh("a".into())),Action::Noop)}
 #[test] fn lease_cancel_replace(){let mut l=Lease::new(tool(),Duration::from_secs(5));l.cancel();assert_eq!(l.act(State::Fresh("dialog-open".into())),Action::Noop);l.replace(tool(),Duration::from_secs(5));assert_eq!(l.act(State::Fresh("dialog-open".into())),Action::Run("press-save".into()))}
 #[test] fn sensor_ttl_and_verifier(){let r=SensorReading{value:"dialog-open".to_string(),at:Instant::now()-Duration::from_secs(10),ttl:Duration::from_secs(1)};assert_eq!(r.state(Instant::now()),State::Stale);assert!(verify("dialog-open",State::Fresh("saved".into()),"saved"));assert!(!verify("saved",State::Stale,"saved"))}
}
