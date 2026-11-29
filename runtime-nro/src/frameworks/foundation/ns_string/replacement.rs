/* MPL 2.0: https://mozilla.org/MPL/2.0/ */
//! UTF-16 range replacement: indexes/counts are Foundation code units, not bytes.
#[derive(Debug,PartialEq)]pub enum Error{Range,Options}
pub fn replace(source:&[u16],needle:&[u16],replacement:&[u16],options:u32,location:u32,length:u32)->Result<(Vec<u16>,u32),Error>{
 let start=location as usize;let end=start.checked_add(length as usize).ok_or(Error::Range)?;
 if end>source.len(){return Err(Error::Range);}
 // Literal/default, case insensitive, backwards and anchored searches.
 // Numeric/locale/regular-expression options are explicitly unsupported.
 if options&!15!=0{return Err(Error::Options);}
 if needle.is_empty()||needle.len()>end-start{return Ok((source.to_vec(),0));}
 let equal=|a:u16,b:u16|a==b || options&1!=0 && match(char::from_u32(a.into()),char::from_u32(b.into())){(Some(a),Some(b))=>a.to_lowercase().eq(b.to_lowercase()),_=>false};
 let matches=|i:usize|source[i..i+needle.len()].iter().zip(needle).all(|(&a,&b)|equal(a,b));
 let mut positions=Vec::new();
 if options&4!=0 {
  let mut right=end;
  while right>=start+needle.len(){let i=right-needle.len();if matches(i){positions.push(i);right=i;}else if options&8!=0{break;}else{right-=1;}}
  positions.reverse();
 }else{
  let mut i=start;
  while i+needle.len()<=end{if matches(i){positions.push(i);i+=needle.len();}else if options&8!=0{break;}else{i+=1;}}
 }
 let mut out=Vec::new();let mut previous=0;
 for &i in &positions{out.extend_from_slice(&source[previous..i]);out.extend_from_slice(replacement);previous=i+needle.len();}
 out.extend_from_slice(&source[previous..]);Ok((out,positions.len().try_into().expect("Foundation replacement count")))
}
#[cfg(test)]mod tests{use super::*;fn check(s:&str,n:&str,r:&str,o:u32,range:(u32,u32),expected:&str,count:u32){let enc=|x:&str|x.encode_utf16().collect::<Vec<_>>();let(v,c)=replace(&enc(s),&enc(n),&enc(r),o,range.0,range.1).unwrap();assert_eq!(String::from_utf16(&v).unwrap(),expected);assert_eq!(c,count);}
 #[test]fn zero_one_many_and_growth(){check("abc","z","x",0,(0,3),"abc",0);check("abc","b","LONG",0,(0,3),"aLONGc",1);check("abcabc","abc","!",2,(0,6),"!!",2);check("aaaa","aa","",0,(0,4),"",2);}
 #[test]fn restricted_range_unicode_and_boundaries(){check("é🙂é","é","Z",0,(1,2),"é🙂é",0);check("aXaX","X","Y",0,(0,2),"aYaX",1);check("abc","","X",0,(0,3),"abc",0);check("abc","a","X",0,(3,0),"abc",0);check("","a","x",0,(0,0),"",0);assert_eq!(replace(&[1],&[1],&[],0,2,0),Err(Error::Range));assert_eq!(replace(&[],&[],&[],0,u32::MAX,1),Err(Error::Range));}
 #[test]fn case_backwards_anchored_non_game(){check("ABab","ab","X",1,(0,4),"XX",2);check("aaa","aa","X",4,(0,3),"aX",1);check("aa-aa","aa","X",8,(0,5),"X-aa",1);check("aa-aa","aa","X",12,(0,5),"aa-X",1);assert_eq!(replace(&[],&[],&[],64,0,0),Err(Error::Options));}
}
