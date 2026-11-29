/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSTimeZone`.

use crate::frameworks::foundation::{ns_string, NSInteger, NSTimeInterval};
use crate::objc::{autorelease, id, nil, release, retain, ClassExports, HostObject, NSZonePtr};
use crate::{msg, objc_classes};

#[derive(Default)]
pub struct State {
    system_time_zone: Option<id>,
    default_time_zone: Option<id>,
}

struct NSTimeZoneHostObject {
    // NSString*
    time_zone: id,
    offset: NSInteger,
}
impl HostObject for NSTimeZoneHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSTimeZone: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(NSTimeZoneHostObject {
        time_zone: nil,
        offset: 0,
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

+ (id)timeZoneWithName:(id)tz_name {
    let new: id = msg![env; this alloc];
    let new: id = msg![env; new initWithName:tz_name];
    autorelease(env, new)
}

+ (id)timeZoneForSecondsFromGMT:(NSInteger)seconds {
    if !(-86400..=86400).contains(&seconds) { return nil; }
    let name = ns_string::from_rust_string(env, format!("GMT{}{:02}:{:02}", if seconds<0 {'-'} else {'+'}, seconds.abs()/3600, (seconds.abs()/60)%60));
    let new: id = msg![env; this alloc];
    let object = env.objc.borrow_mut::<NSTimeZoneHostObject>(new);
    object.time_zone = name; object.offset = seconds;
    autorelease(env, new)
}

+ (id)localTimeZone {
    // According to docs, `localTimeZone` is not cached in contrast to
    // `systemTimeZone`
    let gmt_tz_name: id = ns_string::get_static_str(env, "GMT");
    msg![env; this timeZoneWithName:gmt_tz_name]
}

+ (id)systemTimeZone {
    if let Some(system_time_zone) = env.framework_state.foundation.ns_time_zone.system_time_zone {
        system_time_zone
    } else {
        let new: id = msg![env; this alloc];
        let gmt_tz_name: id = ns_string::get_static_str(env, "GMT");
        let new: id = msg![env; new initWithName:gmt_tz_name];
        env.framework_state.foundation.ns_time_zone.system_time_zone = Some(new);
        new
    }
}

+ (id)defaultTimeZone {
    if let Some(zone) = env.framework_state.foundation.ns_time_zone.default_time_zone { zone }
    else { msg![env; this systemTimeZone] }
}

+ (())setDefaultTimeZone:(id)zone {
    let zone = if zone == nil { None } else { Some(retain(env, zone)) };
    let old = std::mem::replace(&mut env.framework_state.foundation.ns_time_zone.default_time_zone, zone);
    if let Some(old) = old { release(env, old); }
}

- (())dealloc {
    let tz_name = env.objc.borrow_mut::<NSTimeZoneHostObject>(this).time_zone;
    release(env, tz_name);
    env.objc.dealloc_object(this, &mut env.mem)
}

- (id)initWithName:(id)tz_name { // NSString *
    if tz_name == nil { release(env, this); return nil; }
    let name = ns_string::to_rust_string(env, tz_name);
    let Some(offset) = fixed_offset(&name) else { release(env, this); return nil; };
    let copy: id = msg![env; tz_name copy];
    let object = env.objc.borrow_mut::<NSTimeZoneHostObject>(this);
    let old = std::mem::replace(&mut object.time_zone, copy); object.offset = offset;
    release(env, old);
    this
}

- (id)name {
    env.objc.borrow_mut::<NSTimeZoneHostObject>(this).time_zone
}

- (id)abbreviation {
    msg![env; this name]
}

- (NSInteger)secondsFromGMT {
    env.objc.borrow::<NSTimeZoneHostObject>(this).offset
}

- (NSInteger)secondsFromGMTForDate:(id)_date { msg![env; this secondsFromGMT] }
- (bool)isDaylightSavingTime { false }
- (bool)isDaylightSavingTimeForDate:(id)_date { false }
- (NSTimeInterval)daylightSavingTimeOffset { 0.0 }

// NSCopying implementation
- (id)copyWithZone:(NSZonePtr)_zone {
    retain(env, this)
}

@end

};

// This HLE runtime has no IANA/DST database. Recognize fixed zones, return nil
// for unsupported names instead of silently assigning the wrong offset.
fn fixed_offset(name: &str) -> Option<NSInteger> {
    match name { "GMT"|"UTC"|"Etc/UTC"|"Etc/GMT" => return Some(0), "Asia/Tokyo" => return Some(32400), _=>{} }
    let rest = name.strip_prefix("GMT").or_else(||name.strip_prefix("UTC"))?;
    let (sign, rest) = if let Some(r)=rest.strip_prefix('+'){(1,r)}else{(-1,rest.strip_prefix('-')?)};
    if rest.is_empty() || !rest.bytes().all(|b|b.is_ascii_digit() || b==b':') {return None;}
    let (h,m) = if let Some((h,m))=rest.split_once(':'){(h.parse::<i32>().ok()?,m.parse::<i32>().ok()?)}else if rest.len()==4{(rest[..2].parse().ok()?,rest[2..].parse().ok()?)}else{(rest.parse().ok()?,0)};
    (h<=23 && h>=0 && (0..60).contains(&m)).then_some(sign*(h*3600+m*60))
}

#[cfg(test)] mod tests { use super::*;
    #[test] fn zone_names_validate_offsets(){assert_eq!(fixed_offset("GMT"),Some(0));assert_eq!(fixed_offset("UTC-03:30"),Some(-12600));assert_eq!(fixed_offset("Asia/Tokyo"),Some(32400));assert_eq!(fixed_offset("GMT+2460"),None);assert_eq!(fixed_offset("America/New_York"),None);}
}
