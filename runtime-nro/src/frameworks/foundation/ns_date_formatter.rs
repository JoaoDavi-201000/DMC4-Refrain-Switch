/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSDateFormatter`.
//!
//! Resources:
//! - Apple's [Introduction to Data Formatting Programming Guide For Cocoa](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/DataFormatting/DataFormatting.html)
//! - [Unicode Technical Standard #35](https://unicode.org/reports/tr35/tr35-10.html#Date_Format_Patterns)

use crate::libc::time::timestamp_to_calendar_date;
use crate::frameworks::foundation::{ns_string, NSTimeInterval};
use crate::objc::{autorelease, id, msg, msg_class, nil, release, objc_classes, ClassExports, HostObject, NSZonePtr};

struct NSDateFormatterHostObject {
    date_format: Option<id>,
    time_zone: id,
}
impl HostObject for NSDateFormatterHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSDateFormatter: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::new(NSDateFormatterHostObject {
        date_format: None,
        time_zone: nil,
    });
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (())setDateFormat:(id)format { // NSString *
    let date_format: id = msg![env; format copy];
    let old = env.objc.borrow_mut::<NSDateFormatterHostObject>(this).date_format.replace(date_format);
    if let Some(old) = old { release(env, old); }
}

- (id)dateFormat { env.objc.borrow::<NSDateFormatterHostObject>(this).date_format.unwrap_or(nil) }

- (())setTimeZone:(id)zone {
    // Copy before release also makes self-assignment safe. nil resets to default.
    let copy: id = msg![env; zone copy];
    let old = std::mem::replace(&mut env.objc.borrow_mut::<NSDateFormatterHostObject>(this).time_zone, copy);
    release(env, old);
}

- (id)timeZone {
    let zone = env.objc.borrow::<NSDateFormatterHostObject>(this).time_zone;
    if zone == nil { msg_class![env; NSTimeZone defaultTimeZone] } else { zone }
}

- (())dealloc {
    let object = env.objc.borrow::<NSDateFormatterHostObject>(this);
    let (format, zone) = (object.date_format, object.time_zone);
    if let Some(format) = format { release(env, format); }
    release(env, zone);
    env.objc.dealloc_object(this, &mut env.mem)
}

- (id)stringFromDate:(id)date {
    if date == nil { return nil; }
    let date_format = env.objc.borrow::<NSDateFormatterHostObject>(this).date_format.unwrap_or(nil);
    let format = if date_format == nil { String::new() } else { ns_string::to_rust_string(env, date_format).into_owned() };
    log_dbg!("date_format before: {:?}", format);

    let ti: NSTimeInterval = msg![env; date timeIntervalSince1970];
    let zone: id = msg![env; this timeZone];
    let offset: i32 = msg![env; zone secondsFromGMTForDate:date];
    let format = numeric_format(&format, ti, offset);
    log_dbg!("date_format after: {:?}", format);

    let res = ns_string::from_rust_string(env, format);
    autorelease(env, res)
}

@end

};

// Fixed numeric patterns used by the guest. Quoted literals are never replaced.
fn numeric_format(format: &str, unix_seconds: f64, offset: i32) -> String {
    let shifted = (unix_seconds.floor() as i64).checked_add(i64::from(offset)).unwrap();
    let tm = timestamp_to_calendar_date(shifted.try_into().expect("date outside supported 32-bit epoch"));
    let mut out = String::new();
    let mut chars = format.chars().peekable(); let mut quoted = false;
    while let Some(c) = chars.next() {
        if c == '\'' { if chars.peek() == Some(&'\'') { chars.next(); out.push('\''); } else { quoted = !quoted; } continue; }
        if quoted || !c.is_ascii_alphabetic() { out.push(c); continue; }
        let mut n = 1; while chars.peek() == Some(&c) { chars.next(); n += 1; }
        let value = match c {
            'y'|'Y' => if n == 2 { (tm.tm_year+1900).rem_euclid(100) } else { tm.tm_year+1900 },
            'M' => { assert!(n <= 2, "localized month patterns unsupported"); tm.tm_mon+1 },
            'd' => tm.tm_mday, 'H' => tm.tm_hour, 'h' => (tm.tm_hour+11)%12+1,
            'm' => tm.tm_min, 's' => tm.tm_sec,
            'a' => { out.push_str(if tm.tm_hour < 12 { "AM" } else { "PM" }); continue; },
            'Z' => { let minutes=offset.abs()/60; out.push_str(&format!("{}{:02}{:02}", if offset<0{'-'}else{'+'},minutes/60,minutes%60)); continue; },
            _ => unimplemented!("unsupported date pattern {c}"),
        };
        out.push_str(&format!("{value:0n$}"));
    }
    assert!(!quoted, "unterminated date literal"); out
}

#[cfg(test)] mod tests {
    use super::*;
    #[test] fn objc_time_zone_ownership_and_private_guest_date_caller(){
        let ipa=std::env::var("DMC4_TEST_IPA").unwrap();
        let data=crate::fs::BundleData::open_ipa(std::path::Path::new(&ipa)).unwrap();
        let (bundle,fs)=crate::bundle::Bundle::new_bundle_and_fs_from_host_path(data,true).unwrap();
        let mut options=crate::options::Options::default();options.headless=true;
        let mut runtime=crate::Environment::new(bundle,fs,options,vec![]).unwrap();let env=&mut runtime;
        env.prepare_guest_fixture();
        let pool:id=msg_class![env; NSAutoreleasePool new];
        let formatter:id=msg_class![env; NSDateFormatter new];
        let format=ns_string::from_rust_string(env,"yyyyMMddHHmmss".into());
        ()=msg![env; formatter setDateFormat:format];release(env,format);
        let zone:id=msg_class![env; NSTimeZone timeZoneForSecondsFromGMT:(-3600i32)];
        let before:u32=msg![env; zone retainCount];
        ()=msg![env; formatter setTimeZone:zone];let count:u32=msg![env; zone retainCount];assert_eq!(count,before+1);
        ()=msg![env; formatter setTimeZone:zone];let count:u32=msg![env; zone retainCount];assert_eq!(count,before+1);
        let date:id=msg_class![env; NSDate dateWithTimeIntervalSince1970:978307200.0f64];
        let text:id=msg![env; formatter stringFromDate:date];assert_eq!(ns_string::to_rust_string(env,text),"20001231230000");
        ()=msg![env; formatter setTimeZone:nil];let count:u32=msg![env; zone retainCount];assert_eq!(count,before);
        let reset:id=msg![env; formatter timeZone];let offset:i32=msg![env; reset secondsFromGMT];assert_eq!(offset,0);
        ()=msg_class![env; NSTimeZone setDefaultTimeZone:zone];let reset:id=msg![env; formatter timeZone];assert_eq!(reset,zone);
        ()=msg_class![env; NSTimeZone setDefaultTimeZone:nil];
        let negative:id=msg_class![env; NSTimeZone timeZoneForSecondsFromGMT:(-1800i32)];let name:id=msg![env; negative name];assert_eq!(ns_string::to_rust_string(env,name),"GMT-00:30");
        release(env,formatter);
        // Execute the real private CloudiaDB caller through the ARMv7 JIT,
        // exercising its UTC formatter message chain without guest main.
        use crate::abi::CallFromHost;
        let output:id=crate::abi::GuestFunction::from_addr_with_thumb_bit(0x8e088).call_from_host(env,(nil,0u32));
        let text=ns_string::to_rust_string(env,output);assert_eq!(text.len(),14);assert!(text.bytes().all(|b|b.is_ascii_digit()));
        release(env,pool);
    }
    #[test] fn fixed_dates_offsets_and_literals() {
        assert_eq!(numeric_format("yyyy-MM-dd'T'HH:mm:ss Z", 978307200.0, 0), "2001-01-01T00:00:00 +0000");
        assert_eq!(numeric_format("yyyyMMddHHmmss", 978307200.9, -3600), "20001231230000");
        assert_eq!(numeric_format("yyyy-MM-dd HH:mm:ss", 978307200.0, 32400), "2001-01-01 09:00:00");
        assert_eq!(numeric_format("'clock' h:mm a", 978307200.0, 0), "clock 12:00 AM");
    }
}
