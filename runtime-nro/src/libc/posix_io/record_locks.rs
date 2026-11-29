/* This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. https://mozilla.org/MPL/2.0/. */
//! POSIX process-owned byte locks, local to the single emulated process.
//! No host-wide or cross-process lock guarantee is implied.
#[derive(Clone,Copy,Debug,PartialEq)]
pub(super) struct Lock {pub start:u64,pub end:u64,pub owner:i32,pub write:bool}
#[derive(Default)] pub(super) struct Locks {pub records:Vec<Lock>}
fn overlaps(a:Lock,b:Lock)->bool {a.start<b.end && b.start<a.end}
impl Locks {
    pub fn conflict(&self,wanted:Lock)->Option<Lock>{self.records.iter().copied().find(|old|old.owner!=wanted.owner && (old.write||wanted.write) && overlaps(*old,wanted))}
    pub fn change(&mut self,wanted:Lock,unlock:bool)->Result<(),()> {
        if !unlock && self.conflict(wanted).is_some(){return Err(());}
        let mut next=Vec::new();
        for old in self.records.drain(..) {
            if old.owner==wanted.owner && overlaps(old,wanted) {
                if old.start<wanted.start {next.push(Lock{end:wanted.start,..old});}
                if old.end>wanted.end {next.push(Lock{start:wanted.end,..old});}
            } else {next.push(old);}
        }
        if !unlock {next.push(wanted);}
        next.sort_by_key(|l|(l.owner,l.start));
        let mut merged:Vec<Lock>=Vec::new();
        for lock in next {if let Some(last)=merged.last_mut(){if last.owner==lock.owner && last.write==lock.write && last.end==lock.start {last.end=lock.end;continue;}}merged.push(lock);}
        self.records=merged;Ok(())
    }
    pub fn close_process(&mut self,owner:i32){self.records.retain(|l|l.owner!=owner);}
}
#[cfg(test)] mod tests {use super::*;
    #[test] fn conflicts_split_upgrade_unlock_and_close(){let mut l=Locks::default();let a=Lock{start:0,end:100,owner:0,write:false};l.change(a,false).unwrap();l.change(Lock{owner:1,..a},false).unwrap();let write=Lock{start:25,end:75,owner:0,write:true};assert!(l.change(write,false).is_err());l.close_process(1);l.change(write,false).unwrap();assert_eq!(l.records.len(),3);assert!(l.conflict(Lock{owner:1,..write}).is_some());assert!(l.conflict(write).is_none());l.change(Lock{start:40,end:60,..write},true).unwrap();assert_eq!(l.records.len(),4);l.close_process(0);assert!(l.records.is_empty());}
}
