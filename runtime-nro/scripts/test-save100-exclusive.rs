// MPL-2.0. Compile the actual migration implementation under SDK sharing restrictions.
#[path="../src/saves100.rs"] mod actual;
mod log{pub fn write_line(s:&str){println!("{s}");}}
fn main(){
 let args:Vec<String>=std::env::args().collect();let root=std::path::PathBuf::from(&args[1]);let resume=args[2]=="resume";let negative=args.get(3).is_some_and(|s|s=="expect-eio");
 if root.exists(){std::fs::remove_dir_all(&root).unwrap();}std::fs::create_dir_all(root.join("jp.co.capcom.devil4us/Documents")).unwrap();
 let legacy=root.join("jp.co.capcom.devil4us/Documents/AutoSave");let bytes=vec![42u8;336];std::fs::write(&legacy,&bytes).unwrap();
 let target=root.join("default/jp.co.capcom.devil4us/Documents/AutoSave");let staged=root.join(".legacy-stage100-default/Documents/AutoSave");
 if resume{std::fs::write(root.join(".legacy-claim100"),"default").unwrap();std::fs::create_dir_all(staged.parent().unwrap()).unwrap();std::fs::create_dir_all(target.parent().unwrap()).unwrap();std::fs::write(&staged,&bytes[..100]).unwrap();std::fs::write(&target,&bytes[..80]).unwrap();}
 let result=actual::prepare(&root,"default","jp.co.capcom.devil4us");
 if negative{assert_eq!(result.unwrap_err().raw_os_error(),Some(5));println!("REPRODUCED: before-fix actual migration EIO, case={}",args[2]);}
 else{let p=result.unwrap();assert_eq!(p,root.join("default/jp.co.capcom.devil4us"));assert_eq!(std::fs::read(&target).unwrap(),bytes);assert_eq!(std::fs::read(&staged).unwrap(),bytes);assert!(root.join(".legacy-complete100").exists());println!("PASS: actual migration verifies after close, case={}",args[2]);}
 assert_eq!(std::fs::read(&legacy).unwrap(),bytes);std::fs::remove_dir_all(root).unwrap();
}
