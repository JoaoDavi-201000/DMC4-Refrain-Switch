// SPDX-License-Identifier: MPL-2.0
// Nintendo Switch port-specific source; developed under the LunarX Studios project identity.
/* MPL-2.0: https://mozilla.org/MPL/2.0/ */
//! Selected-user backing directories. No Horizon save container or guest path change.
use std::{fs::{self,OpenOptions},io::{self,Read,Write},path::{Path,PathBuf},sync::OnceLock};
static PROFILE:OnceLock<String>=OnceLock::new();
static MIGRATION:std::sync::Mutex<()>=std::sync::Mutex::new(());
const BUNDLE:&str="jp.co.capcom.devil4us";
const MAX_FILES:usize=1024;
const MAX_BYTES:u64=64*1024*1024;
pub fn key(uid:Option<[u64;2]>)->String {
    match uid.filter(|u|u[0]!=0||u[1]!=0){Some(u)=>format!("{:016x}{:016x}",u[0],u[1]),None=>"default".into()}
}
pub fn initialize(){
    #[cfg(target_os="horizon")]
    {
        unsafe extern "C"{fn dmc4_account100(out:*mut u64)->u32;}
        let mut uid=[0;2]; let result=unsafe{dmc4_account100(uid.as_mut_ptr())};
        let selected=result==0&&(uid[0]!=0||uid[1]!=0);
        let value=key(selected.then_some(uid));
        use digest::Digest;
        let fingerprint=sha1::Sha1::digest(value.as_bytes());
        crate::log::write_line(&format!("SAVE100_PROFILE: source={} fingerprint={:02x}{:02x}{:02x}{:02x} account_result={result:#x}",if selected{"preselected"}else{"default"},fingerprint[0],fingerprint[1],fingerprint[2],fingerprint[3]));
        let _=PROFILE.set(value);
    }
}
pub fn profile()->&'static str{PROFILE.get().map_or("default",String::as_str)}
fn valid_profile(s:&str)->bool{s=="default"||s.len()==32&&s.bytes().all(|b|b.is_ascii_hexdigit()&& !b.is_ascii_uppercase())}
pub fn path(base:&Path,profile:&str,bundle:&str)->io::Result<PathBuf>{
    if !valid_profile(profile)||bundle!=BUNDLE{return Err(io::Error::other("invalid sandbox identity"));}
    Ok(if profile=="default"{base.join("default").join(bundle)}else{base.join("users").join(profile).join(bundle)})
}
fn regular(p:&Path)->io::Result<bool>{match fs::symlink_metadata(p){Ok(m)=>{if m.file_type().is_symlink(){Err(io::Error::other("symlink rejected"))}else{Ok(m.is_file())}},Err(e)if e.kind()==io::ErrorKind::NotFound=>Ok(false),Err(e)=>Err(e)}}
fn safe_dir(p:&Path)->io::Result<()>{
    if let Some(parent)=p.parent(){if !parent.as_os_str().is_empty(){safe_dir(parent)?;}}
    match fs::symlink_metadata(p){Ok(m)if m.is_dir()&&!m.file_type().is_symlink()=>Ok(()),Ok(_)=>Err(io::Error::other("non-directory sandbox ancestor")),Err(e)if e.kind()==io::ErrorKind::NotFound=>fs::create_dir(p),Err(e)=>Err(e)}
}
fn inventory(root:&Path,relative:&Path,depth:usize,items:&mut Vec<(PathBuf,bool,u64)>,total:&mut u64)->io::Result<()>{
    if depth>8{return Err(io::Error::other("legacy depth bound"));}
    let mut entries=fs::read_dir(root.join(relative))?.collect::<io::Result<Vec<_>>>()?;entries.sort_by_key(|e|e.file_name());
    for e in entries{
        let m=fs::symlink_metadata(e.path())?;let is_dir=m.is_dir();
        if m.file_type().is_symlink()||!is_dir&&!m.is_file(){return Err(io::Error::other("legacy special file rejected"));}
        let r=relative.join(e.file_name());*total=total.checked_add(if is_dir{0}else{m.len()}).ok_or_else(||io::Error::other("legacy size overflow"))?;
        items.push((r.clone(),is_dir,m.len()));if items.len()>MAX_FILES||*total>MAX_BYTES{return Err(io::Error::other("legacy migration bound"));}
        if is_dir{inventory(root,&r,depth+1,items,total)?;}
    }Ok(())
}
fn equal(a:&Path,b:&Path)->io::Result<bool>{
    if !regular(a)?||!regular(b)?||fs::metadata(a)?.len()!=fs::metadata(b)?.len(){return Ok(false);}
    let(mut a,mut b)=(fs::File::open(a)?,fs::File::open(b)?);let(mut x,mut y)=([0u8;8192],[0u8;8192]);
    loop{let nx=a.read(&mut x)?;let ny=b.read(&mut y)?;if nx!=ny||x[..nx]!=y[..ny]{return Ok(false);}if nx==0{return Ok(true);}}
}
fn copy_verified(src:&Path,target:&Path,size:u64)->io::Result<()> {
    let mut input=fs::File::open(src)?;
    let mut offset=0;
    let mut output=match OpenOptions::new().write(true).create_new(true).open(target){
        Ok(f)=>f,
        Err(e)if e.kind()==io::ErrorKind::AlreadyExists=>{
            if !regular(target)?{return Err(io::Error::other("special migration output"));}
            let mut existing=fs::File::open(target)?;offset=existing.metadata()?.len();
            if offset>size{return Err(io::Error::other("existing save differs; retained"));}
            let(mut x,mut y)=([0u8;8192],[0u8;8192]);let mut left=offset;
            while left>0{let n=left.min(8192)as usize;input.read_exact(&mut x[..n])?;existing.read_exact(&mut y[..n])?;if x[..n]!=y[..n]{return Err(io::Error::other("existing save differs; retained"));}left-=n as u64;}
            // Horizon disallows acquiring a writer while a reader owns this file.
            drop(existing);
            OpenOptions::new().append(true).open(target)?
        },Err(e)=>return Err(e)
    };
    if io::copy(&mut input.take(size-offset+1),&mut output)?!=size-offset{return Err(io::Error::other("legacy short/changed copy"));}
    output.sync_all()?;
    // libnx stat opens a read handle too. Close the durable writer before either
    // metadata or byte verification; otherwise Horizon reports a sharing error.
    drop(output);
    if !equal(src,target)?{return Err(io::Error::other("legacy copy verification failed"));}Ok(())
}
/// Claim before copying; only that profile can resume an interrupted migration.
/// Files are staged and verified, then published individually without replacing
/// existing saves. A conflicting or partial marker fails safely with legacy intact.
pub fn prepare(base:&Path,profile:&str,bundle:&str)->io::Result<PathBuf>{
    let _guard=MIGRATION.lock().map_err(|_|io::Error::other("migration lock poisoned"))?;
    crate::log::write_line("SAVE100_PREPARE_BEGIN");
    let result=prepare_locked(base,profile,bundle);
    if let Err(e)=&result{crate::log::write_line(&format!("SAVE100_PREPARE_ERROR: {e}"));}
    else{crate::log::write_line("SAVE100_PREPARE_READY");}
    result
}
fn step<T>(operation:&str,result:io::Result<T>)->io::Result<T>{result.map_err(|e|io::Error::new(e.kind(),format!("operation={operation}; errno={:?}; {e}",e.raw_os_error())))}
fn prepare_locked(base:&Path,profile:&str,bundle:&str)->io::Result<PathBuf>{
    let dest=path(base,profile,bundle)?;let legacy=base.join(bundle);let claim=base.join(".legacy-claim100");let done=base.join(".legacy-complete100");
    step("base-directory",safe_dir(base))?;
    let owner=if regular(&claim)?{Some(fs::read_to_string(&claim)?)}else{None};
    if let Some(ref owner)=owner{if !valid_profile(owner){return Err(io::Error::other("incomplete legacy claim; original retained"));}}
    if owner.as_deref().is_some_and(|s|s!=profile)||regular(&done)?{safe_dir(&dest)?;return Ok(dest);}
    if owner.is_none()&&dest.exists(){safe_dir(&dest)?;return Ok(dest);}
    if !legacy.exists(){safe_dir(&dest)?;return Ok(dest);}
    // Validate all legacy entries before creating a claim or profile output.
    let mut items=Vec::new();let mut total=0;step("legacy-directory",safe_dir(&legacy))?;step("legacy-inventory",inventory(&legacy,Path::new(""),0,&mut items,&mut total))?;
    if owner.is_none(){
        match OpenOptions::new().write(true).create_new(true).open(&claim){
            Ok(mut f)=>{f.write_all(profile.as_bytes())?;f.sync_all()?;},
            Err(e)if e.kind()==io::ErrorKind::AlreadyExists=>return prepare_locked(base,profile,bundle),Err(e)=>return Err(e)
        }
    }
    let stage=base.join(format!(".legacy-stage100-{profile}"));safe_dir(&stage)?;safe_dir(&dest)?;
    for(r,dir,size)in &items{
        let src=legacy.join(r);let staged=stage.join(r);let target=dest.join(r);
        if *dir{safe_dir(&staged)?;safe_dir(&target)?;continue;}
        // A claim belongs to this profile; a partial publication can resume only
        // after every existing byte matches the original. Never truncate/replace.
        step("stage-copy-and-verify",copy_verified(&src,&staged,*size))?;
        step("publish-copy-and-verify",copy_verified(&staged,&target,*size))?;
    }
    // Source may have changed: verify the complete inventory before declaring done.
    let(mut after,mut bytes)=(Vec::new(),0);inventory(&legacy,Path::new(""),0,&mut after,&mut bytes)?;
    if after!=items{return Err(io::Error::other("legacy changed during migration"));}
    for(r,dir,_)in &items{if !dir&&!equal(&legacy.join(r),&dest.join(r))?{return Err(io::Error::other("legacy changed during migration"));}}
    let mut f=OpenOptions::new().write(true).create_new(true).open(&done)?;f.write_all(profile.as_bytes())?;f.sync_all()?;
    crate::log::write_line(&format!("SAVE100_MIGRATION: verified=true entries={} bytes={total} original_preserved=true",items.len()));Ok(dest)
}
#[cfg(test)]mod tests{
 use super::*;
 fn root(name:&str)->PathBuf{let p=std::env::temp_dir().join(format!("dmc4-save100-{name}-{}",std::process::id()));if p.exists(){fs::remove_dir_all(&p).unwrap();}fs::create_dir_all(&p).unwrap();p}
 #[test]fn release100_uid_identity_default_and_traversal(){let a=key(Some([1,2]));let b=key(Some([2,1]));assert_ne!(a,b);assert_eq!(key(Some([0,0])),"default");assert_eq!(key(None),"default");assert_eq!(path(Path::new("saves"),&a,BUNDLE).unwrap(),Path::new("saves/users").join(a).join(BUNDLE));assert!(path(Path::new("saves"),"../x",BUNDLE).is_err());}
 #[test]fn release100_profile_isolation_copy_once_original_intact(){let r=root("isolation");let old=r.join(BUNDLE);fs::create_dir_all(old.join("Library/Preferences")).unwrap();fs::write(old.join("Library/Preferences/test.plist"),b"legacy").unwrap();let a=key(Some([1,2]));let b=key(Some([3,4]));let pa=prepare(&r,&a,BUNDLE).unwrap();assert_eq!(fs::read(pa.join("Library/Preferences/test.plist")).unwrap(),b"legacy");fs::write(pa.join("Library/Preferences/test.plist"),b"A").unwrap();let pb=prepare(&r,&b,BUNDLE).unwrap();assert!(!pb.join("Library/Preferences/test.plist").exists());assert_eq!(fs::read(old.join("Library/Preferences/test.plist")).unwrap(),b"legacy");assert_eq!(prepare(&r,&a,BUNDLE).unwrap(),pa);assert_eq!(fs::read(pa.join("Library/Preferences/test.plist")).unwrap(),b"A");fs::remove_dir_all(r).unwrap();}
 #[test]fn release100_existing_profile_never_overwritten_and_default_migrates(){let r=root("existing");fs::create_dir_all(r.join(BUNDLE)).unwrap();fs::write(r.join(BUNDLE).join("save"),b"old").unwrap();let a=key(Some([11,22]));let pa=path(&r,&a,BUNDLE).unwrap();fs::create_dir_all(&pa).unwrap();fs::write(pa.join("save"),b"new").unwrap();prepare(&r,&a,BUNDLE).unwrap();assert_eq!(fs::read(pa.join("save")).unwrap(),b"new");let pd=prepare(&r,"default",BUNDLE).unwrap();assert_eq!(fs::read(pd.join("save")).unwrap(),b"old");fs::remove_dir_all(r).unwrap();}
 #[test]fn release100_interrupted_claim_resumes_and_other_user_is_clean(){let r=root("resume");fs::create_dir_all(r.join(BUNDLE)).unwrap();fs::write(r.join(BUNDLE).join("save"),b"old").unwrap();let a=key(Some([101,202]));fs::write(r.join(".legacy-claim100"),a.as_bytes()).unwrap();let pb=prepare(&r,&key(Some([303,404])),BUNDLE).unwrap();assert!(!pb.join("save").exists());let stage=r.join(format!(".legacy-stage100-{a}"));fs::create_dir_all(&stage).unwrap();fs::write(stage.join("save"),b"o").unwrap();let target=path(&r,&a,BUNDLE).unwrap();fs::create_dir_all(&target).unwrap();fs::write(target.join("save"),b"ol").unwrap();let pa=prepare(&r,&a,BUNDLE).unwrap();assert_eq!(fs::read(pa.join("save")).unwrap(),b"old");fs::remove_dir_all(r).unwrap();}
 #[test]fn release100_migration_bounds_and_partial_claim_fail_without_data_loss(){let r=root("bounds");fs::create_dir_all(r.join(BUNDLE)).unwrap();for i in 0..1025{fs::write(r.join(BUNDLE).join(format!("f{i}")),b"x").unwrap();}assert!(prepare(&r,"default",BUNDLE).is_err());assert!(!r.join(".legacy-claim100").exists());fs::write(r.join(".legacy-claim100"),b"bad").unwrap();assert!(prepare(&r,"default",BUNDLE).is_err());assert_eq!(fs::read_dir(r.join(BUNDLE)).unwrap().count(),1025);fs::remove_dir_all(r).unwrap();}
 #[cfg(unix)]#[test]fn release100_legacy_symlink_is_rejected(){let r=root("symlink");fs::create_dir_all(r.join(BUNDLE)).unwrap();std::os::unix::fs::symlink("/etc/passwd",r.join(BUNDLE).join("link")).unwrap();assert!(prepare(&r,"default",BUNDLE).is_err());assert!(!r.join(".legacy-claim100").exists());fs::remove_dir_all(r).unwrap();}
}
